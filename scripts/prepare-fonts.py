"""Subset the released Gizlet Runtime's two fonts, including all screen and pilot-name characters."""
import sys,hashlib,shutil
from pathlib import Path
from fontTools import subset
from fontTools.ttLib import TTFont
R=Path(__file__).resolve().parents[1];src=Path(sys.argv[1]);target=R/'assets/fonts';target.mkdir(parents=True,exist_ok=True)
chars=set(chr(n) for n in range(32,127))
for p in list((R/'src').rglob('*.rs'))+[R/'assets/data/parts.json',R/'assets/data/liveries.json']:
    chars.update(c for c in p.read_text() if ord(c)>127 and c.isprintable())
# Every character the official pinyin dictionary can commit must have a glyph.
interface_chars=''.join(sorted(chars))
zh=R/'assets/ime/zh.bin'
if zh.exists():
    # The table binary contains padding/other scripts; keep only CJK
    # ideographs and punctuation that can actually appear in candidates.
    for c in zh.read_bytes().decode('utf-8','ignore'):
        o=ord(c)
        if 0x4E00<=o<=0x9FFF or 0x3000<=o<=0x303F or 0xFF00<=o<=0xFFEF:
            chars.add(c)
lines=[]
for weight in ['Regular','Bold']:
    name=f'GizletSans-{weight}.ttf';font=TTFont(src/name);available=font.getBestCmap()
    missing=[c for c in chars if ord(c) not in available]
    if missing:raise ValueError('Missing characters: '+''.join(sorted(missing)))
    sub=subset.Subsetter();sub.populate(text=''.join(sorted(chars)));sub.subset(font);font.save(target/name)
    lines.append(hashlib.sha256((src/name).read_bytes()).hexdigest()+'  '+name)
(target/'source-sha256.txt').write_text('\n'.join(lines)+'\n');(target/'chars.txt').write_text(''.join(sorted(chars)))
(target/'interface.txt').write_text(interface_chars)
for n in ['Atkinson-OFL.txt','Noto-OFL.txt','Phosphor-MIT.txt','NOTICE.txt']:shutil.copyfile(src/n,target/n)
