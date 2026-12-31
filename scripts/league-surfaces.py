"""Print three scale-model playfields; bake table lighting and cast shadows from the collision layout."""
from pathlib import Path
import math,json
import numpy as np
from PIL import Image,ImageDraw,ImageFont,ImageFilter,ImageOps,ImageEnhance
root=Path(__file__).resolve().parents[1];dest=root/'assets/textures';src=root/'art/material-originals'
scenery=Image.open(src/'league-stage-cycloramas.jpg').convert('RGB')
N=1024
font=lambda n:ImageFont.truetype(str(root/'assets/fonts/GizletSans-Bold.ttf'),n)
maps=json.loads((root/'assets/arenas/layout.json').read_text())
# Print coordinates are plane UVs, not screen pixels.
def uv(x,z):return ((x/28+.5)*N,(z/22+.5)*N)
pal=[('#265a60','#386b69','#548780','#a5c5a9','#dfa96e'),('#56444c','#70585b','#a67c6a','#d5b298','#f0b96f'),('#28304e','#394667','#526792','#9badc8','#91d6d0')]
for i,(base,panel,rule,ink,accent) in enumerate(pal):
    H=scenery.height; strip=scenery.crop((0,H*i//3+7,scenery.width,H*(i+1)//3-7)).resize((2048,512),Image.Resampling.LANCZOS)
    # Close the longitude seam by folding a small section of the artwork into each edge.
    for x in range(72):
        a=strip.crop((x,0,x+1,512));b=strip.crop((2047-x,0,2048-x,512));f=.5*(1-x/72)
        strip.paste(Image.blend(a,b,f),(x,0));strip.paste(Image.blend(b,a,f),(2047-x,0))
    strip.save(dest/f'league-sky-{i}.png',optimize=True)
    tile=Image.new('RGB',(N,N),base);d=ImageDraw.Draw(tile)
    def line(seq,col=rule,w=3):d.line(seq,fill=col,width=w,joint='curve')
    def txt(x,y,s,n,col):d.text((x,y),s,font=font(n),fill=col,stroke_width=0)
    def box(x,y,w,h,c=panel):d.rounded_rectangle((x,y,x+w,y+h),radius=7,fill=c)
    def ring(x,y,r,a,b,col=rule,w=3):d.arc((x-r,y-r,x+r,y+r),a,b,fill=col,width=w)
    if i==0:
        # Broad enamel inserts with calibration verniers and drafted corner marks.
        for x,y in [(86,112),(739,112),(86,673),(739,673)]:
            d.polygon([(x,y+36),(x+40,y),(x+195,y),(x+195,y+225),(x+158,y+258),(x,y+258)],fill=panel)
            for k in range(7):line([(x+12,y+60+k*23),(x+(43 if k%3==0 else 28),y+60+k*23)],ink,2)
        for r in (117,127,189):
            for a in (15,105,195,285):ring(512,512,r,a,a+57,rule,3 if r==189 else 5)
        for a in range(0,360,15):
            rad=math.radians(a);p=lambda k:(512+math.cos(rad)*k,512+math.sin(rad)*k)
            line([p(142),p(155 if a%45==0 else 148)],ink,3)
        for x in (310,716):
            for y in (160,850):line([(x-17,y),(x+17,y)],ink,2);line([(x,y-17),(x,y+17)],ink,2)
        words=['METRIC','WORKS'];serial='M / 01'
    elif i==1:
        # A corrugated loading apron with folded lane ends and stencilled bay IDs.
        for col in range(4):
            for row in range(6):
                x,y=40+col*238,35+row*163
                d.rounded_rectangle((x,y,x+231,y+156),radius=7,outline=panel,width=5)
                for xx in (x+11,x+216):line([(xx,y+12),(xx+5,y+12)],rule,3)
        for x in (201,801):
            for y in range(70,969,30):d.polygon([(x,y),(x+19,y-12),(x+19,y-2),(x,y+10)],fill=accent)
        for x in (320,697):
            line([(x,93),(x,393),(x+(-1 if x<512 else 1)*37,439)],ink,5)
            for y in range(595,944,44):line([(x,y),(x,y+24)],ink,4)
        for y in (137,828):txt(220,y,'BAY',22,ink);txt(220,y+20,'04',48,rule)
        words=['FREIGHT','UNION'];serial='P / 02'
    else:
        for x,y in [(512,512),(55,60),(969,964)]:
            for rad in (100,154,240,319,329):
                for a in (12,132,252):ring(x,y,rad,a,a+88,rule,3 if rad!=329 else 5)
        for k in range(72):
            a=k*math.tau/72;r=329;xx=512+r*math.cos(a);yy=512+r*math.sin(a)
            d.ellipse((xx-3,yy-3,xx+3,yy+3),fill=ink)
        for pts in [[(60,210),(182,301),(113,510),(201,643)],[(734,135),(873,263),(787,454),(949,596),(860,795)]]:
            line(pts,rule,2)
            for x,y in pts:d.ellipse((x-7,y-7,x+7,y+7),fill=panel,outline=ink,width=2)
        words=['ASTRAL','CIRCUIT'];serial='A / 03'
    for y,s in [(76,1),(948,-1)]:
        line([(339,y),(368,y+s*30),(650,y+s*30),(681,y)],rule,4)
        for j in range(4):line([(458+j*28,y),(470+j*28,y),(478+j*28,y+s*8)],accent,4)
    for x in (25,982):
        line([(x,40),(x,984)],rule,4)
        for k in range(41):
            y=39+k*23;line([(x,y),(x+(14 if k%5==0 else 6),y)],ink,2)
    # Manufacturer's silkscreen, off the main firing axis.
    for x,y in [(68,390),(722,600)]:
        txt(x,y,serial,22,accent);txt(x,y+32,words[0],30,ink);txt(x,y+64,words[1],30,ink)
        line([(x,y+109),(x+128,y+109)],rule,4)
    # Flush access plates, slotted drains and rubbed panel lips baked into
    # the playfield. These stay flat under the feet and share its one texture.
    for cx,cy in [(148,310),(804,378),(234,725),(857,778)]:
        w,h=[(110,68),(125,78),(101,83)][i]
        p=[(cx-w//2+9,cy-h//2),(cx+w//2,cy-h//2),(cx+w//2,cy+h//2-9),
           (cx+w//2-9,cy+h//2),(cx-w//2,cy+h//2),(cx-w//2,cy-h//2+9)]
        d.polygon(p,fill=panel);d.line(p+[p[0]],fill=base,width=5)
        line([p[5],p[0],p[1]],rule,3)
        for k in range(5):
            x=cx-23+k*11;line([(x,cy+12),(x+10,cy-12)],base,5)
        for x in (cx-w//2+12,cx+w//2-12):
            for y in (cy-h//2+11,cy+h//2-11):
                d.ellipse((x-3,y-3,x+3,y+3),fill=ink);line([(x-2,y),(x+2,y)],rule,1)
    for y in (210,810):
        for x in range(352,675,32):
            d.rounded_rectangle((x,y,x+25,y+7),radius=2,fill=base,outline=rule,width=2)
    # Printed shadows from each solid volume; raking key light falls from the far left.
    mask=Image.new('L',(N,N));md=ImageDraw.Draw(mask)
    for x,z,w,dep,h,mat,y,r,solid in maps[i][7:]:
        if not solid or h+y<.35:continue
        p=[uv(x+sx*w/2,z+sz*dep/2) for sx,sz in [(-1,-1),(1,-1),(1,1),(-1,1)]]
        dx,dy=(h+y)*16,(h+y)*11
        shifted=[(a+dx,b+dy) for a,b in p];md.polygon(shifted,fill=155)
        if y<.3:
            for j in range(4):md.polygon([p[j-1],p[j],shifted[j],shifted[j-1]],fill=155)
    yy,xx=np.mgrid[0:N,0:N]/N
    material=['cutting-mat','paper-harbor','orbital-stand'][i]
    paper=np.asarray(ImageOps.grayscale(Image.open(src/f'{material}.jpg')).resize((N,N)),dtype=float)/255.
    grain=np.random.default_rng(53+i).normal(0,.006,(N,N));shadow=np.asarray(mask.filter(ImageFilter.GaussianBlur(8)),dtype=float)/255.
    light=(.78+.26*np.exp(-((xx-.36)**2/.18+(yy-.55)**2/.38))+.08*(1-yy)+grain+(paper-.5)*.06-shadow*.44)
    rgb=np.asarray(tile,dtype=float)*light[:,:,None];Image.fromarray(np.uint8(np.clip(rgb,0,255))).save(dest/f'field-{i}.png',optimize=True)
    # Four broadly shaded mould surfaces for the obstacle meshes. Keep detail large enough to read at distance.
    atlas=Image.new('RGB',(1024,1024));ad=ImageDraw.Draw(atlas)
    for j in range(4):
        x=j%2*512;y=j//2*512
        colors=[['#497978','#6b9a91','#b49069','#91ac96'],['#9b735c','#b59173','#7e655f','#d2a773'],['#51608b','#758aab','#686d89','#95b3b7']][i];ad.rectangle((x,y,x+511,y+511),fill=colors[j])
        # Bevel shadows and diagonal brace plates repeat across the atlas;
        # the broad raised lips remain readable from a battle camera.
        ad.rounded_rectangle((x+13,y+14,x+498,y+499),radius=22,outline=base,width=8)
        ad.line([(x+26,y+421),(x+26,y+57),(x+53,y+30),(x+459,y+30)],fill=rule,width=6)
        for ax,ay in [(46,48),(468,48),(46,466),(468,466)]:
            ad.ellipse((x+ax-7,y+ay-7,x+ax+7,y+ay+7),fill=base)
            ad.line((x+ax-3,y+ay-2,x+ax+3,y+ay+2),fill=ink,width=3)
        if i==1:
            for k in range(0,512,13):ad.line((x+5,y+k,x+507,y+k),fill='#ad876d' if j==1 else colors[j],width=2)
            ad.rectangle((x+83,y+95,x+168,y+171),outline='#836955',width=5)
            ad.line((x+95,y+149,x+112,y+119,x+129,y+149,x+145,y+119),fill='#836955',width=5)
        else:
            ad.line([(x+28,y+136),(x+55,y+108),(x+196,y+108)],fill=rule,width=4)
            for k in (0,1,2):ad.rectangle((x+49+k*16,y+130,x+57+k*16,y+144),fill=ink)
    atlas.save(dest/f'league-shell-{i}.png',optimize=True)
cards=Image.new('RGB',(704,330))
for i in range(3):
    sky=Image.open(dest/f'league-sky-{i}.png')
    cards.paste(sky.crop((0,134,2048,454)).resize((704,110),Image.Resampling.LANCZOS),(0,i*110))
cards.save(dest/'league-posters.png',optimize=True)
