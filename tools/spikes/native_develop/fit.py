import csv, os, math, sys, glob
from PIL import Image, ImageFilter
ROOTS=[os.environ.get('PSM_PKG_ITEMS','psm-c1-package/items')]  # a collector package's items folder
def co_path(name):
    for it in glob.glob(ROOTS[0]+'/*'):
        for r in csv.DictReader(open(it+'/photos.csv')):
            if r['raw_path'].endswith('/'+name+'.ARW'):
                p=r['adjusted_preview_path']; return f"{it}/adjusted_previews/{p.split('/')[-2]}-{os.path.basename(p)}", it.split('/')[-1]
def load(name, W=384, H=256):
    cp,item=co_path(name)
    co=Image.open(cp).convert('RGB').resize((W,H),Image.BOX)
    na=Image.open(name+'-native.jpg').convert('RGB').resize((W,H),Image.BOX)
    return list(na.getdata()), list(co.getdata()), item
def lin(c): c/=255; return c/12.92 if c<=0.04045 else ((c+0.055)/1.055)**2.4
def lab(p):
    r,g,b=(lin(v) for v in p)
    x=(0.4124*r+0.3576*g+0.1805*b)/0.95047; y=0.2126*r+0.7152*g+0.0722*b; z=(0.0193*r+0.1192*g+0.9505*b)/1.08883
    f=lambda t: t**(1/3) if t>0.008856 else 7.787*t+16/116
    fx,fy,fz=f(x),f(y),f(z); return (116*fy-16, 500*(fx-fy), 200*(fy-fz))
def de2000(a,b):
    L1,a1,b1=a; L2,a2,b2=b
    C1=math.hypot(a1,b1); C2=math.hypot(a2,b2); Cb=(C1+C2)/2
    G=0.5*(1-math.sqrt(Cb**7/(Cb**7+25**7))); a1p=(1+G)*a1; a2p=(1+G)*a2
    C1p=math.hypot(a1p,b1); C2p=math.hypot(a2p,b2)
    h1=math.degrees(math.atan2(b1,a1p))%360; h2=math.degrees(math.atan2(b2,a2p))%360
    dL=L2-L1; dC=C2p-C1p
    dh=0 if C1p*C2p==0 else (h2-h1 if abs(h2-h1)<=180 else (h2-h1-360 if h2-h1>180 else h2-h1+360))
    dH=2*math.sqrt(C1p*C2p)*math.sin(math.radians(dh/2))
    Lb=(L1+L2)/2; Cbp=(C1p+C2p)/2
    hb=(h1+h2) if C1p*C2p==0 else ((h1+h2)/2 if abs(h1-h2)<=180 else ((h1+h2+360)/2 if h1+h2<360 else (h1+h2-360)/2))
    T=1-0.17*math.cos(math.radians(hb-30))+0.24*math.cos(math.radians(2*hb))+0.32*math.cos(math.radians(3*hb+6))-0.20*math.cos(math.radians(4*hb-63))
    SL=1+0.015*(Lb-50)**2/math.sqrt(20+(Lb-50)**2); SC=1+0.045*Cbp; SH=1+0.015*Cbp*T
    RT=-2*math.sqrt(Cbp**7/(Cbp**7+25**7))*math.sin(math.radians(60*math.exp(-((hb-275)/25)**2)))
    return math.sqrt((dL/SL)**2+(dC/SC)**2+(dH/SH)**2+RT*(dC/SC)*(dH/SH))
def feats(p):
    r,g,b=(v/255 for v in p); return [r,g,b,r*r,g*g,b*b,r*g,r*b,g*b,r*g*b,1.0]
def solve(A,y):
    n=len(A[0]); M=[[sum(A[k][i]*A[k][j] for k in range(len(A))) for j in range(n)] for i in range(n)]
    v=[sum(A[k][i]*y[k] for k in range(len(A))) for i in range(n)]
    for i in range(n): M[i][i]+=1e-6
    for i in range(n):
        piv=max(range(i,n),key=lambda r:abs(M[r][i])); M[i],M[piv]=M[piv],M[i]; v[i],v[piv]=v[piv],v[i]
        for r in range(n):
            if r!=i:
                f=M[r][i]/M[i][i]; M[r]=[a-f*b for a,b in zip(M[r],M[i])]; v[r]-=f*v[i]
    return [v[i]/M[i][i] for i in range(n)]
def stats(na,co,coef=None):
    ds=[]
    for i in range(0,len(na),3):
        p=na[i]
        if coef: f=feats(p); p=tuple(max(0,min(255,255*sum(c*x for c,x in zip(cf,f)))) for cf in coef)
        ds.append(de2000(lab(p),lab(co[i])))
    ds.sort(); return sum(ds)/len(ds), ds[int(len(ds)*0.95)]
train=sys.argv[1].split(','); tests=sys.argv[2].split(',')
A=[];Y=[[],[],[]]
for n in train:
    na,co,_=load(n)
    for p,q in zip(na,co):
        A.append(feats(p)); [Y[c].append(q[c]/255) for c in range(3)]
A=A[::2]; Y=[y[::2] for y in Y]
coef=[solve(A,Y[c]) for c in range(3)]
print(f"trained on {train}")
print(f"{'photo':10s} {'item':14s} {'raw mean/p95':>14s} {'fitted mean/p95':>16s}")
for n in train+tests:
    na,co,item=load(n); m0,p0=stats(na,co); m1,p1=stats(na,co,coef)
    print(f"{n:10s} {item:14s} {m0:6.1f} /{p0:5.1f}   {m1:6.1f} /{p1:5.1f}{'   (train)' if n in train else ''}")
import json
json.dump(coef, open('coef.json','w'))
