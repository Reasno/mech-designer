"""Render the shipped meshes without liveries; measure all four-view silhouette pairs."""
from itertools import combinations
from pathlib import Path
import json, math, struct
import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
TRIM = (1, 0, 2, 3, 5, 4)
VIEWS = ((0, 0), (90, 0), (37, 18), (-145, 18))
slots = json.loads((ROOT/'assets/data/parts.json').read_text())['slots'][:4]
items = sum(slots, [])
part_count = len(items)
mesh_count = part_count + len(TRIM)

def raw_meshes(filename):
    data = (ROOT/'assets/models'/filename).read_bytes()
    assert data[:8] == b'MDK1' + struct.pack('<I', mesh_count)
    pos, all_parts = 8, []
    for _ in range(mesh_count):
        groups, pos = data[pos], pos+1
        verts = []
        for _ in range(groups):
            _, n = struct.unpack_from('<BI', data, pos)
            pos += 5
            verts.append(np.ndarray((n, 3), '<f4', buffer=data, offset=pos, strides=(21, 4)).copy())
            pos += 21*n
        all_parts.append(np.concatenate(verts).reshape(-1, 3, 3))
    assert pos == len(data)
    return all_parts

def meshes(filename):
    all_parts = raw_meshes(filename)
    return [np.concatenate([m,all_parts[part_count+TRIM[i]]]) if i<len(TRIM) else m
            for i,m in enumerate(all_parts[:part_count])]

def render(mesh, yaw, pitch, size=112):
    y, p = map(math.radians, (yaw, pitch))
    c,s,k,t = math.cos(y),math.sin(y),math.cos(p),math.sin(p)
    v = mesh @ np.array([[c,0,-s],[s*t,-k,c*t],[s*k,t,c*k]]).T
    xy = v[:,:,:2]
    lo, hi = xy.min(axis=(0,1)), xy.max(axis=(0,1))
    xy = (xy-(hi+lo)*0.5)*((size-8)/max(hi-lo)) + size*0.5
    normal = np.cross(v[:,1]-v[:,0],v[:,2]-v[:,0])
    normal /= np.maximum(1e-8,np.linalg.norm(normal,axis=1))[:,None]
    light = (90+145*np.abs(normal@[-.4,-.7,.5])).astype(int)
    im = Image.new('L',(size,size)); draw = ImageDraw.Draw(im)
    for i in v[:,:,2].mean(1).argsort():
        draw.polygon([tuple(pt) for pt in xy[i]],fill=int(light[i]))
    return im

def font(n):
    return ImageFont.truetype(str(ROOT/'assets/fonts/GizletSans-Bold.ttf'), n)

def sheet(images):
    out=Image.new('RGB',(max(map(len, slots))*232+64,915),'#15262b');d=ImageDraw.Draw(out)
    d.text((36,21),'机甲设计师   /   部件图鉴',font=font(37),fill='#f4ead1')
    d.text((38,80),f'{part_count} 件装配部件     ·     前斜 / 侧面     ·     同色模型',font=font(19),fill='#a2c6c0')
    offset = 0
    for band, slot in enumerate(slots):
        for col, part in enumerate(slot):
            row=images[offset+col];x=36+col*232;y=134+band*190
            d.text((x,y),['核心','底盘','动力','武装'][band]+'   /   0'+str(col+1),font=font(15),fill='#dcb17a')
            for j,k in enumerate((2,1)):
                clay=row[k].convert('RGB');out.paste(clay,(x+108*j,y+23),row[k].point(lambda n:255 if n else 0))
            d.text((x,y+140),part['name'],font=font(23),fill='#f2ebdb')
        offset += len(slot)
    out.save(ROOT/'previews/part-profiles.png')

def main():
    pairs=list(combinations(range(part_count),2))
    records=[{'parts':[items[i]['id'],items[j]['id']], 'iou':[]} for i,j in pairs]
    raw_names=[p['id'] for p in items]+['trim:'+items[TRIM.index(i)]['id'] for i in range(6)]
    raw_pairs=list(combinations(range(mesh_count),2))
    raw_records=[{'parts':[raw_names[i],raw_names[j]],'iou':[]} for i,j in raw_pairs]
    for level,file in enumerate(['parts.bin','parts-lod1.bin','parts-lod2.bin']):
        pictures=[[render(mesh,*v) for v in VIEWS] for mesh in meshes(file)]
        if level==0:sheet(pictures)
        masks=[[np.asarray(im)>0 for im in row] for row in pictures]
        for r,(i,j) in zip(records,pairs):
            score=np.mean([(a & b).sum()/(a | b).sum() for a,b in zip(masks[i],masks[j])])
            r['iou'].append(round(float(score),4))
        raw=raw_meshes(file)
        for i in list(range(len(TRIM)))+list(range(part_count,mesh_count)):
            views=[np.asarray(render(raw[i],*v))>0 for v in VIEWS]
            if i<6:masks[i]=views
            else:masks.append(views)
        for r,(i,j) in zip(raw_records,raw_pairs):
            score=np.mean([(a&b).sum()/(a|b).sum() for a,b in zip(masks[i],masks[j])])
            r['iou'].append(round(float(score),4))
    records.sort(key=lambda r:-r['iou'][0])
    raw_records.sort(key=lambda r:-r['iou'][0])
    (ROOT/'validation/part-silhouettes.json').write_text(json.dumps({'views':VIEWS,'resolution':112,'lod':['near','mid','far'],'pairs':records,'rawPairs':raw_records},separators=(',',':'))+'\n')
    print('Maximum near/mid/far:',[max(r['iou'][k] for r in records) for k in range(3)])
    for pair in [('core3','core4'),('arm0','arm1'),('base0','base1'),('drive4','drive5')]:
        print(pair,next(r['iou'] for r in records if tuple(r['parts'])==pair))
if __name__=='__main__':main()
