from pathlib import Path
from PIL import Image,ImageEnhance
R=Path(__file__).resolve().parents[1]; dst=R/'assets/textures';dst.mkdir(parents=True,exist_ok=True)
for path in [R/'art/material-originals'/(name+'.jpg') for name in ('mechs','cutting-mat','paper-harbor','orbital-stand')]:
    im=Image.open(path).convert('RGB');w,h=im.size;out=Image.new('RGB',(1024,1024))
    for row in range(2):
        for col in range(2):
            tile=im.crop((col*w//2+8,row*h//2+8,(col+1)*w//2-8,(row+1)*h//2-8)).resize((512,512),Image.Resampling.LANCZOS)
            out.paste(ImageEnhance.Contrast(tile).enhance(.94),(col*512,row*512))
    out.save(dst/(path.stem+'.png'),optimize=True)
