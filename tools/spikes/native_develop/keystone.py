import math, itertools
from PIL import Image, ImageFilter, ImageOps
W,H=2560,1707
import sys
# usage: python3 keystone.py <Capture One adjusted preview.jpg> (from a collector package; native JPEG beside it)
co=Image.open(sys.argv[1]).convert('L')
na=Image.open('DSC09640-native.jpg').convert('L')
diag=math.hypot(W,H); f=0.723725020885468*diag
def matmul(A,B): return [[sum(A[i][k]*B[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
def inv(m):
    a,b,c=m[0];d,e,f_=m[1];g,h,i=m[2]
    A=e*i-f_*h;B=-(d*i-f_*g);C=d*h-e*g;D=-(b*i-c*h);E=a*i-c*g;F=-(a*h-b*g);G=b*f_-c*e;Hh=-(a*f_-c*d);I=a*e-b*d
    det=a*A+b*B+c*C; return [[A/det,D/det,G/det],[B/det,E/det,Hh/det],[C/det,F/det,I/det]]
def rx(t): c,s=math.cos(t),math.sin(t); return [[1,0,0],[0,c,-s],[0,s,c]]
def ry(t): c,s=math.cos(t),math.sin(t); return [[c,0,s],[0,1,0],[-s,0,c]]
def rz(t): c,s=math.cos(t),math.sin(t); return [[c,-s,0],[s,c,0],[0,0,1]]
K=[[f,0,W/2],[0,f,H/2],[0,0,1]]; Ki=inv(K)
def apply(Hm,x,y):
    X=Hm[0][0]*x+Hm[0][1]*y+Hm[0][2]; Y=Hm[1][0]*x+Hm[1][1]*y+Hm[1][2]; Z=Hm[2][0]*x+Hm[2][1]*y+Hm[2][2]; return X/Z,Y/Z
def inside(q,x,y):
    s=None
    for i in range(4):
        (x1,y1),(x2,y2)=q[i],q[(i+1)%4]; c=(x2-x1)*(y-y1)-(y2-y1)*(x-x1)
        if s is None: s=c>0
        elif (c>0)!=s: return False
    return True
def render(tY,tX,rot,order):
    R={'xyz':lambda:matmul(rz(rot),matmul(ry(tX),rx(tY))),'zyx':lambda:matmul(rx(tY),matmul(ry(tX),rz(rot)))}[order]()
    Hm=matmul(K,matmul(R,Ki))  # forward: source -> output
    q=[apply(Hm,x,y) for x,y in [(0,0),(W,0),(W,H),(0,H)]]
    cx=sum(p[0] for p in q)/4; cy=sum(p[1] for p in q)/4
    lo,hi=0.1,3.0
    for _ in range(40):
        m=(lo+hi)/2; hw,hh=m*W/2,m*H/2
        if all(inside(q,cx+sx*hw,cy+sy*hh) for sx in(-1,1) for sy in(-1,1)): lo=m
        else: hi=m
    hw,hh=lo*W/2,lo*H/2
    # output pixel (u,v) -> crop rect point -> source via inverse H
    Hi=inv(Hm); sx=2*hw/W; sy=2*hh/H; T=[[sx,0,cx-hw],[0,sy,cy-hh],[0,0,1]]
    M=matmul(Hi,T); M=[[v/M[2][2] for v in row] for row in M]
    return na.transform((W,H),Image.PERSPECTIVE,(M[0][0],M[0][1],M[0][2],M[1][0],M[1][1],M[1][2],M[2][0],M[2][1]),Image.BICUBIC)
def edges(im): return list(ImageOps.autocontrast(im.resize((480,320),Image.BOX).filter(ImageFilter.FIND_EDGES).filter(ImageFilter.GaussianBlur(1.5))).getdata())
def corr(a,b):
    n=len(a); ma=sum(a)/n; mb=sum(b)/n
    num=sum((x-ma)*(y-mb) for x,y in zip(a,b)); da=math.sqrt(sum((x-ma)**2 for x in a)); db=math.sqrt(sum((y-mb)**2 for y in b)); return num/(da*db)
E=edges(co)
base=corr(edges(na),E); print(f"no keystone: edge correlation {base:.3f}")
best=None
for sY,sX,sR,order in itertools.product((1,-1),(1,-1),(1,-1),('xyz','zyx')):
    im=render(math.radians(10.5848007202148*sY),math.radians(-2.69241166114807*sX),math.radians(1.30350947380066*sR),order)
    c=corr(edges(im),E)
    if best is None or c>best[0]: best=(c,sY,sX,sR,order,im)
print(f"best: corr {best[0]:.3f} signs tiltY={best[1]} tiltX={best[2]} rot={best[3]} order={best[4]}")
best[5].save('DSC09640-native-keystone.jpg',quality=90)
