"""Bake a small RGB mask: heat bloom, chipped paint and cut metal."""
from pathlib import Path
import random
from PIL import Image, ImageDraw, ImageFilter
rng=random.Random(57);size=256
heat=Image.new('L',(size,size));chips=heat.copy();cuts=heat.copy()
for _ in range(42):
    x,y=rng.randrange(size),rng.randrange(size);r=rng.randrange(6,24)
    ImageDraw.Draw(heat).ellipse((x-r,y-r,x+r,y+r),fill=rng.randrange(60,205))
    for _ in range(6):
        a,b=x+rng.randrange(-r,r),y+rng.randrange(-r,r);k=rng.randrange(2,8)
        ImageDraw.Draw(chips).polygon([(a-k,b),(a-1,b-k//2),(a+k,b-2),(a+1,b+k//2)],fill=rng.randrange(110,250))
    for j in range(rng.randrange(1,4)):
        a,b=x+j*2,y+j*3;length=rng.randrange(8,30)
        ImageDraw.Draw(cuts).line([(a,b),(a+length*.55,b-length*.22),(a+length,b-length*.49)],fill=rng.randrange(125,245),width=rng.choice([1,2]))
Image.merge('RGB',(heat.filter(ImageFilter.GaussianBlur(3)),chips,cuts)).save(Path(__file__).resolve().parents[1]/'assets/textures/armor-wear.png')
