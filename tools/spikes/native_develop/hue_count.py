import sys, glob, colorsys
from PIL import Image
files = glob.glob(sys.argv[1] + '/**/*.jpg', recursive=True)
bins = [0]*24; total = 0; per_file = [set() for _ in files]
for i, f in enumerate(files):
    im = Image.open(f).convert('RGB'); im.thumbnail((256, 256))
    for r, g, b in im.getdata():
        total += 1
        h, s, v = colorsys.rgb_to_hsv(r/255, g/255, b/255)
        if s >= 0.35 and v >= 0.25:
            k = int(h*24) % 24; bins[k] += 1; per_file[i].add(k)
print(f"{len(files)} photos, {total} pixels sampled; saturated pixels by 15deg hue bin:")
names = {0:'red',1:'red-orange',2:'orange',3:'orange-yellow',4:'yellow',5:'yellow',6:'yellow-green',7:'green',8:'green',9:'green',10:'green-cyan',11:'cyan',12:'cyan',13:'cyan-blue',14:'sky blue',15:'blue',16:'blue',17:'blue-violet',18:'violet',19:'purple',20:'magenta',21:'magenta',22:'pink',23:'rose'}
for k in range(24):
    n = sum(1 for p in per_file if k in p)
    print(f"{k*15:3d}-{k*15+15:3d} {names[k]:13s} {bins[k]/total*100:7.3f}% of pixels  in {n:2d}/{len(files)} photos")
