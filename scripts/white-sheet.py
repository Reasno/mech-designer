"""Create the reference / clay turntable from delivered PNGs and engine triangle counts."""
import json,struct
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont,ImageOps

root=Path(__file__).resolve().parents[1]
sizes=[len(slot) for slot in json.loads((root/'assets/data/parts.json').read_text())['slots']]
offsets=[sum(sizes[:k]) for k in range(len(sizes))]
def counts(path):
    data=path.read_bytes()
    assert data[:4]==b'MDK1'
    p=8;values=[]
    for _ in range(struct.unpack_from('<I',data,4)[0]):
        groups=data[p];p+=1;count=0
        for _ in range(groups):
            _,n=struct.unpack_from('<BI',data,p);p+=5+21*n
            assert n%3==0
            count+=n//3
        values.append(count)
    assert p==len(data) and len(values)==sum(sizes)
    return values
def font(n):return ImageFont.truetype(str(root/'assets/fonts/GizletSans-Bold.ttf'),n)
def sheet():
    rows=json.loads((root/'art/studio-builds.json').read_text())
    models=[counts(root/'assets/models'/name) for name in ('parts.bin','parts-lod1.bin','parts-lod2.bin')]
    W,H=2160,2068;im=Image.new('RGB',(W,H),'#1b2327');d=ImageDraw.Draw(im)
    d.text((52,25),'机甲设计师',font=font(47),fill='#faf7ee')
    d.text((550,49),'MECH DESIGNER   /   FORM STUDIES',font=font(24),fill='#a6c4c1')
    for i,t in enumerate(['REFERENCE','CLAY  /  THREE-QUARTER','CLAY  /  SIDE','CLAY  /  REAR']):
        d.text((54+518*i,114),t,font=font(20),fill='#dbb88c')
    for j,(q,k) in enumerate(zip(rows,['paper-swallow','copper-rule','little-bastion'])):
        y=158+630*j
        tris=[sum(a[offsets[s]+n] for s,n in enumerate(q['parts'])) for a in models]
        print(q['name'],tris)
        d.text((54,y),q['name'],font=font(30),fill='#faf7ee')
        d.text((247,y+7),f'{tris[0]:,} TRIANGLES',font=font(21),fill='#9ab3af')
        ref=Image.open(root/'art/references'/(k+'.jpg')).convert('RGB');w,h=ref.size
        ref=ref.crop((int(w*.025),int(h*(.24 if j==2 else .035)),int(w*.592),int(h*(.91 if j==2 else .991))))
        for i,pic in enumerate([ref]+[Image.open(root/'art/white'/(k+tag+'.png')).convert('RGB') for tag in ('','-side','-rear')]):
            im.paste(ImageOps.pad(pic,(508,557),method=Image.Resampling.LANCZOS,color=pic.getpixel((0,0))),(54+i*518,y+49))
    finish=[1,0,2,3,5,4]
    print('Mixed maxima:',[max(m[k]+m[offsets[4]+finish[k]] for k in range(sizes[0]))+
                           sum(max(m[offsets[s]:offsets[s]+sizes[s]]) for s in (1,2,3)) for m in models])
    im.save(root/'art/white-model-studies.jpg',quality=94,subsampling=0,optimize=True)
if __name__=='__main__':sheet()
