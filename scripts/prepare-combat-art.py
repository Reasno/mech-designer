"""Ink emblems and the engraved face of the tabletop battle instruments."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageOps
import math
root=Path(__file__).resolve().parents[1];out=root/'assets/textures'
src=Image.open(root/'art/material-originals/technique-emblems.jpg').convert('L')
sheet=Image.new('RGBA',(6*128,128))
for i in range(6):
    x,y=i%3,i//3;w,h=src.size
    cell=src.crop((int((x+.09)*w/3),int(h*(.045 if y==0 else .615)),int((x+.91)*w/3),int(h*(.385 if y==0 else .963))))
    mask=cell.point(lambda p:max(0,min(255,(185-p)*2)))
    box=mask.getbbox();mask=ImageOps.contain(mask.crop(box),(108,108),Image.Resampling.LANCZOS)
    ink=Image.new('RGBA',mask.size,'white');ink.putalpha(mask)
    sheet.paste(ink,(128*i+(128-mask.width)//2,(128-mask.height)//2))
sheet.save(out/'technique-marks.png',optimize=True)
S=2;im=Image.new('RGBA',(640*S,480*S));d=ImageDraw.Draw(im)
def pts(xy):return [(round(x*S),round(y*S)) for x,y in xy]
def poly(xy,c):d.polygon(pts(xy),fill=c)
def line(xy,c,k=1):d.line(pts(xy),fill=c,width=max(1,round(k*S)))
def rivet(x,y):
    d.ellipse(((x-2)*S,(y-2)*S,(x+2)*S,(y+2)*S),fill='#ac8966')
    line([(x-1,y+.6),(x+1,y-.6)],'#514333',.6)
def plate(xy,fill):
    poly([(x+1,y+2) for x,y in xy],(17,30,28,130));poly(xy,'#b79a73')
    cx=sum(x for x,y in xy)/len(xy);cy=sum(y for x,y in xy)/len(xy)
    poly([(x+(1 if x<cx else -1)*1.4,y+(1 if y<cy else -1)*1.4) for x,y in xy],fill)
deep='#213b39';iv='#f1e8d4';mint='#81ceba';red='#ed9577'
for side in (0,1):
    flip=lambda x:640-x if side else x
    shape=[(11,8),(205,8),(227,26),(209,52),(11,52),(8,48),(8,13)]
    plate([(flip(x),y) for x,y in shape],deep)
    line([(flip(45),15),(flip(194),15)],'#5c7469',.8)
    for a in range(14):line([(flip(21+13*a),44),(flip(23+13*a),40)],'#708579',1)
    rivet(flip(15),14);rivet(flip(207),44)
    x=flip(30);y=29
    if not side:
        d.ellipse(((x-7)*S,(y-7)*S,(x+7)*S,(y+7)*S),outline=mint,width=2*S)
        line([(x-11,y),(x-5,y)],mint);line([(x+5,y),(x+11,y)],mint)
    else:line([(x,y-8),(x+8,y),(x,y+8),(x-8,y),(x,y-8)],red,2)
plate([(248,9),(392,9),(399,16),(392,45),(379,55),(261,55),(248,45),(241,16)],iv)
for i in range(19):
    x=267+i*6;line([(x,49),(x,46 if i%3 else 43)],'#a78c6d',.7)
plate([(9,373),(40,362),(106,362),(117,370),(237,370),(254,386),(254,467),(249,472),(9,472)],deep)
line([(18,404),(245,404)],'#66847b');line([(18,448),(245,448)],'#66796e',.6)
for i in range(9):line([(21+i*7,367),(24+i*7,364)],'#d2ac7f',1)
rivet(16,379);rivet(248,465)
plate([(405,390),(421,378),(554,378),(561,384),(620,384),(632,396),(632,466),(626,472),(407,472),(398,464),(398,405)],iv)
poly([(404,400),(419,386),(468,386),(468,462),(409,462),(404,455)],deep)
for i in range(14):
    a=math.radians(135+270*i/13);cx,cy=436,424
    line([(cx+math.cos(a)*27,cy+math.sin(a)*27),(cx+math.cos(a)*30,cy+math.sin(a)*30)],'#c5ad82',1.3)
line([(476,432),(619,432)],'#bfae8c',.8)
rivet(620,392);rivet(624,463)
im.save(out/'combat-instruments.png',optimize=True)

# The floor is a single printed sheet. Keep the runway quiet and put the
# drafting marks, bold lettering and reflectors along the side lanes.
fontfile=root/'assets/fonts/GizletSans-Bold.ttf'
from PIL import ImageFont, ImageEnhance
for i,(key,palette,title) in enumerate([
    ('cutting-mat',('#234c4c','#2d5b58','#477a6a','#9baf92'),'METRIC   /   01'),
    ('paper-harbor',('#665a4c','#746555','#9a8165','#dac099'),'FREIGHT   /   02'),
    ('orbital-stand',('#343950','#41465d','#646e85','#b9c7c6'),'ORBIT   /   03')]):
    a,b,c,e=palette;tile=Image.new('RGB',(1024,1024),a);p=ImageDraw.Draw(tile)
    for u in range(0,1025,32):
        col=b if u%128 else c;p.line((u,0,u,1024),fill=col,width=1);p.line((0,u,1024,u),fill=col,width=1)
    for x in (25,996):p.line((x,0,x,1024),fill=e,width=3)
    p.rounded_rectangle((60,61,964,963),radius=30,outline=c,width=4)
    for x in (90,871):
        p.rectangle((x,80,x+60,945),fill=b)
        for y in range(95,950,24):p.line((x+13,y,x+(48 if y%48==47 else 27),y),fill=e,width=2)
        for y in (170,743):
            for j in range(4):p.polygon([(x-3,y+j*14),(x+57,y+j*14-8),(x+57,y+j*14-3),(x-3,y+j*14+5)],fill=c)
    for r in (121,129):p.ellipse((512-r,512-r,512+r,512+r),outline=c,width=3)
    p.line((215,512,371,512),fill=e,width=3);p.line((653,512,809,512),fill=e,width=3)
    for y in (111,912):
        p.rounded_rectangle((408,y-36,616,y+36),radius=8,outline=c,width=3)
        for sx in (-1,1):
            x=512+sx*92
            for j in range(3):p.line((x-sx*j*10,y-17,x-sx*(j*10+11),y,x-sx*j*10,y+17),fill=e,width=2)
    for x,y,s in [(175,136,1),(725,829,-1)]:
        p.text((x,y),title,fill=e,font=ImageFont.truetype(str(fontfile),22))
        p.text((x,y+25),f'0{i+1}',fill=c,font=ImageFont.truetype(str(fontfile),82))
    p.polygon([(468,535),(500,473),(515,473),(484,535)],fill=c)
    p.polygon([(494,535),(526,473),(542,473),(510,535)],fill=e)
    # Fine physical surface variation, rather than magnifying one patch.
    tex=ImageOps.grayscale(Image.open(root/'art/material-originals'/f'{key}.jpg')).crop((10,10,1000,760)).resize(tile.size)
    tex=ImageOps.colorize(tex,a,e)
    Image.blend(tile,tex,.075).save(out/f'field-{i}.png',optimize=True)
pan=Image.open(root/'art/material-originals/battle-atelier-panorama.jpg').convert('RGB').resize((2048,512),Image.Resampling.LANCZOS)
pan=ImageEnhance.Color(pan).enhance(.86)
# Blend across the cylindrical seam. Adjacent longitudes share the same edge.
for x in range(80):
    w=(80-x)/160
    l=pan.crop((x,0,x+1,512));r=pan.crop((2047-x,0,2048-x,512))
    pan.paste(Image.blend(l,r,w),(x,0));pan.paste(Image.blend(r,l,w),(2047-x,0))
pan.save(out/'atelier-night.png',optimize=True)
src=Image.open(root/'art/material-originals/battle-ink-plates.jpg').convert('L')
w,h=src.size;atlas=Image.new('RGBA',(512,512))
for i in range(4):
    x=i%2*w//2;y=i//2*h//2;mask=src.crop((x+6,y+6,x+w//2-6,y+h//2-6)).resize((244,244),Image.Resampling.LANCZOS)
    mask=mask.point(lambda p: min(255,max(0,(p-18)*1.14)))
    spr=Image.new('RGBA',mask.size,'white');spr.putalpha(mask);atlas.paste(spr,(i%2*256+6,i//2*256+6))
atlas.save(out/'duel-ink.png',optimize=True)
glow=Image.new('RGBA',(128,128))
for y in range(128):
    for x in range(128):
        r=(((x-63.5)/63.5)**2+((y-63.5)/63.5)**2)**.5
        a=max(0,1-r)
        glow.putpixel((x,y),(255,255,255,round(235*a**2.15)))
glow.save(out/'enamel-glow.png',optimize=True)
