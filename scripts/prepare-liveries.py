"""Produce shell lacquers, printed transfers, and the swatch book used by the game."""
from pathlib import Path
import json
import numpy as np
from PIL import Image, ImageOps, ImageDraw, ImageFont

R=Path(__file__).resolve().parents[1]; A=R/'art/material-originals'; T=R/'assets/textures'
paints=json.loads((R/'assets/data/liveries.json').read_text())['liveries']
src=Image.open(A/'enamel-transfers.jpg').convert('L')
stock=Image.open(T/'mechs.png').convert('RGB')
book=Image.new('RGB',(768,768),'#e9e1ce')
proof=Image.new('RGB',(1100,980),'#ece6d6')
draw=ImageDraw.Draw(proof)
font=ImageFont.truetype(str(R/'assets/fonts/GizletSans-Bold.ttf'),22)
draw.text((24,20),'ENAMEL  /  色样册',font=font,fill='#293f3e')
def image(h):return Image.new('RGB',(256,256),h)
def transfer(i):
    w,h=src.size; x,y=i%4,i//4
    tile=src.crop((x*w//4+12,y*h//4+12,(x+1)*w//4-12,(y+1)*h//4-12))
    return ImageOps.invert(tile).point(lambda n:min(255,max(0,(n-30)*1.22)))
def printmark(canvas,mark,box,ink):
    x,y,w,h=box
    canvas.paste(ink,(x,y,x+w,y+h),mark.resize((w,h),Image.Resampling.LANCZOS))
for i,l in enumerate(paints):
    base,frame,metal,glass=l['colors']; lacquer,ink=l['lacquer'],l['ink']; mark=transfer(i)
    tiles=[]
    for q,h in enumerate((base,frame,metal,glass)):
        tile=image(h);d=ImageDraw.Draw(tile)
        if q==0:
            # One sheet in body space: shoulder caps, a sleeve band, toe caps and a single chest transfer.
            side=1 if i%2 else -1
            for edge in (0,1):
                def pt(x,y):return (x if edge==0 else 255-x,y)
                width=73 if (edge==0)==(side<0) else 56
                d.polygon([pt(0,0),pt(width,0),pt(width-10,51),pt(25,111),pt(0,138)],fill=lacquer)
                d.line([pt(width-8,47),pt(24,111),pt(0,137)],fill=ink,width=2)
                d.polygon([pt(0,119),pt(55,110),pt(55,117),pt(0,126)],fill=lacquer)
            d.polygon([(0,225),(256,208),(256,256),(0,256)],fill=lacquer)
            d.line([(0,226),(256,209)],fill=ink,width=2)
            printmark(tile,mark,(99,45,56,54),ink)
            d.line((105,97,145,97),fill=lacquer,width=2)
        elif q==2:
            d.line((0,27,255,27),fill=ink,width=2)
        patch=stock.crop(((q%2)*512,(q//2)*512,(q%2+1)*512,(q//2+1)*512)).resize((256,256)).convert('L')
        a=np.asarray(patch,dtype=float);gain=np.clip(1+(a-a.mean())/(370 if q in (0,1) else 260),.85,1.14)
        tiles.append(Image.fromarray(np.uint8(np.clip(np.array(tile)*gain[:,:,None],0,255))))
    atlas=Image.new('RGB',(512,512))
    for j,t in enumerate(tiles):atlas.paste(t,(j%2*256,j//2*256))
    atlas.save(T/f'livery-{i:02}.png',optimize=True)
    card=Image.new('RGB',(192,192),base);cd=ImageDraw.Draw(card)
    cd.polygon([(0,0),(54,0),(0,92)],fill=lacquer)
    cd.polygon([(192,82),(192,192),(119,192)],fill=lacquer)
    printmark(card,mark,(29,24,134,136),ink)
    for j,c in enumerate((base,lacquer,frame,metal,glass)):cd.rectangle((j*39,177,(j+1)*39,192),fill=c)
    book.paste(card,(i%4*192,i//4*192))
    x=24+i%5*215;y=68+i//5*300
    proof.paste(card,(x,y));draw.text((x,y+201),f'{i:02d}  '+l['name'],font=font,fill='#243c39')
book.save(T/'enamel-book.png',optimize=True);proof.save(R/'art/liveries-contact.png',optimize=True)
Image.open(A/'atelier-workbench.jpg').resize((960,720),Image.Resampling.LANCZOS).quantize(colors=240).convert('RGB').save(T/'atelier-mat.png',optimize=True)
