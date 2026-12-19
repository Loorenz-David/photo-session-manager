import sys
from PIL import Image, ImageChops, ImageStat
Image.MAX_IMAGE_PIXELS=None
def field(tag):
    a=Image.open(f'out/{tag}-lc.png').convert('L'); b=Image.open(f'out/{tag}-nolc.png').convert('L')
    a=a.resize((a.size[0]//2,a.size[1]//2)); b=b.resize(a.size)
    W,H=a.size; P=48; R=24; res={}
    for gx,cx in enumerate([80, W//4, W//2, 3*W//4, W-80]):
        for gy,cy in enumerate([80, H//2, H-80]):
            # choose the most textured patch near (cx,cy)
            bestv=None
            for ox in range(-60,61,20):
                for oy in range(-60,61,20):
                    x=min(max(cx+ox,P//2+R),W-P//2-R); y=min(max(cy+oy,P//2+R),H-P//2-R)
                    v=ImageStat.Stat(a.crop((x-P//2,y-P//2,x+P//2,y+P//2))).stddev[0]
                    if bestv is None or v>bestv[0]: bestv=(v,x,y)
            v,x,y=bestv; pa=a.crop((x-P//2,y-P//2,x+P//2,y+P//2)); best=None
            for dy in range(-R,R+1):
                for dx in range(-R,R+1):
                    s=sum(ImageStat.Stat(ImageChops.difference(pa,b.crop((x-P//2+dx,y-P//2+dy,x+P//2+dx,y+P//2+dy)))).sum)
                    if best is None or s<best[0]: best=(s,dx,dy)
            res[(gx,gy)]=(best[1]*4,best[2]*4,round(v,1),abs(best[1])==R or abs(best[2])==R)
    return res
f26=field('f26'); f70=field('f70')
for k in sorted(f26):
    a=f26[k]; b=f70[k]
    print(k, 'f26 shift(full px)', a[:2], 'tex', a[2], 'edge' if a[3] else '', '| f70', b[:2], 'tex', b[2], 'edge' if b[3] else '')
