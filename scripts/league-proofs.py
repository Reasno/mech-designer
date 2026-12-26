"""Collect the screen proofs from release playtests. Inputs: control, weapon and performance directories."""
from pathlib import Path
import json,shutil,sys
from PIL import Image,ImageDraw,ImageFont
root=Path(__file__).resolve().parents[1];screens,weapons,perf=map(Path,sys.argv[1:4])
out=root/'previews';font=lambda s:ImageFont.truetype(str(root/'assets/fonts/GizletSans-Bold.ttf'),s)
for p in screens.iterdir():
    if p.is_file() and not p.name.startswith('enamel-'):shutil.copyfile(p,out/p.name)
for p in perf.iterdir():
    if p.is_file() and p.suffix in ('.json','.png'):shutil.copyfile(p,out/p.name)
paint=json.loads((root/'assets/data/liveries.json').read_text())['liveries']
sheet=Image.new('RGB',(1360,1054),'#162e31');draw=ImageDraw.Draw(sheet)
draw.text((24,12),'机甲设计师  /  漆面色样',font=font(32),fill='#f0e6d3')
for i,item in enumerate(paint):
    x=20+(i%5)*266;y=67+(i//5)*327
    im=Image.open(screens/f'enamel-{i:02}.png').crop((294,58,605,320)).resize((251,233),Image.Resampling.LANCZOS)
    sheet.paste(im,(x,y));draw.text((x,y+244),f'{i:02}  '+item['name'],font=font(22),fill='#efe6ce')
    for j,c in enumerate(item['colors']):draw.rectangle((x+j*62,y+284,x+j*62+58,y+291),fill=c)
sheet.save(out/'livery-models.png',optimize=True)
def plate(filename,title,items):
    im=Image.new('RGB',(1304,1116),'#172e33');d=ImageDraw.Draw(im)
    d.rectangle((0,0,1304,5),fill='#cba77c');d.text((15,12),title,font=font(31),fill='#f0e6d3')
    for j,(f,name) in enumerate(items):
        x=10+j%2*648;y=64+j//2*523;im.paste(Image.open(f).convert('RGB').resize((636,477),Image.Resampling.LANCZOS),(x,y))
        d.text((x+3,y+482),name,font=font(24),fill='#caddcb')
    im.save(out/filename,quality=93,subsampling=0)
plate('atelier-ui.jpg','机甲设计师  /  模型工坊',[(screens/'workshop.png','01   制作工作台'),(screens/'livery-paint.png','02   外观涂装'),(weapons/'brief-1.png','03   对战准备'),(screens/'livery-reward.png','04   赛后鉴定')])
plate('league-arenas.jpg','机甲设计师  /  桌面竞技联赛',[(screens/'workshop.png','模型制作工作台')]+[(perf/f'arena-{i}-lod.png',name) for i,name in enumerate(['01   刻度试装台','02   纸盒货港','03   双层星轨展架'])])
record={}
for f in sorted(weapons.glob('*/frames.json')):
    a=json.loads(f.read_text())
    record[f.parent.name]={'frames':len(a),'ticks':[a[0]['tick'],a[-1]['tick']],'target_hp':[a[0]['hp'],a[-1]['hp']],
        'releases':sorted(set(tuple(v) for s in a for v in s['releases'])),'contacts':sorted(set(tuple(v) for s in a for v in s['contacts'])),
        'disc_states':sorted(set(s['disc'] for s in a if s['disc']))}
(root/'validation/weapon-trial.json').write_text(json.dumps(record,indent=2)+'\n')
