from pathlib import Path
import os
from PIL import Image,ImageOps,ImageDraw,ImageFont
R=Path(__file__).resolve().parents[1];F=Path(os.environ.get('GIZLET_FONT_DIR',R/'assets/fonts'))
def face(n,b=False):return ImageFont.truetype(str(F/('GizletSans-Bold.ttf' if b else 'GizletSans-Regular.ttf')),n)
assets=[('paper-swallow','反关节组合','反关节 / 弧弹盘'),('copper-rule','双足组合','双足 / 折光尺'),('little-bastion','履带组合','双履带 / 星簇匣'),('cutting-mat','刻度试装台','开阔通道 / 低量块'),('paper-harbor','纸盒货港','纸箱列 / 两侧坡道'),('orbital-stand','双层星轨展架','上环断口 / 下层通道')]
for n,items in enumerate([assets[:3],assets[3:]]):
    W,H=1600,1236;im=Image.new('RGB',(W,H),'#142a30');d=ImageDraw.Draw(im)
    d.rectangle((0,0,W,8),fill='#d7a56a');d.text((52,35),'机甲设计师  /  '+('机体制作对照' if n==0 else '场景制作对照'),font=face(46,True),fill='#f0eadb')
    d.text((54,108),'MODEL WORKSHOP     •     ART STUDIES     /     0'+str(n+1),font=face(23,True),fill='#88d8cc')
    xs=[236,688,1140];ww=410;hh=280
    for j,title in enumerate(['01   文生图参考','02   Blender 白模','03   着色模型']):d.text((xs[j],170),title,font=face(28,True),fill='#efbe86')
    for i,(k,title,sub) in enumerate(items):
        y=230+i*326;d.line((50,y-14,W-50,y-14),fill='#365458',width=2);d.text((52,y+66),title,font=face(29,True),fill='#f0eadb')
        for t,part in enumerate(sub.split(' / ')):d.text((54,y+121+t*33),part,font=face(22),fill='#a6c4c1')
        for j,p in enumerate([R/'art/references'/(k+'.jpg'),R/'art/white'/(k+'.png'),R/'art/painted'/(k+'.png')]):
            pic=Image.open(p).convert('RGB')
            if j==0 and n==0:pic=pic.crop((0,0,int(pic.width*.62),pic.height))
            bg=pic.getpixel((0,0));panel=Image.new('RGB',(ww,hh),bg);fit=ImageOps.contain(pic,(ww,hh),Image.Resampling.LANCZOS);panel.paste(fit,((ww-fit.width)//2,(hh-fit.height)//2));im.paste(panel,(xs[j],y))
    im.save(R/'art'/('机体制作对照.jpg' if n==0 else '场景制作对照.jpg'),quality=92,optimize=True)
