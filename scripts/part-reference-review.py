"""Build an offline reference/mesh/browser contact sheet. Argument: part trial screenshot folder."""
import base64, io, json, runpy, sys
from pathlib import Path
import numpy as np
from PIL import Image

R=Path(__file__).resolve().parents[1]
M=runpy.run_path(str(R/'scripts/part-silhouettes.py'))
render,raw,assembled,trim=M['render'],M['raw_meshes'],M['meshes'],M['TRIM']
shots=Path(sys.argv[1]); refs=R/'art/references'
slots=json.loads((R/'assets/data/parts.json').read_text())['slots']
trials=json.loads((R/'validation/part-trials.json').read_text())
scores={(r['id'],r['mode']):r for r in trials['rows']}
pairs=json.loads((R/'validation/part-silhouettes.json').read_text())['pairs']
files=['parts.bin','parts-lod1.bin','parts-lod2.bin']
geo=[raw(f) for f in files]; on=[assembled(f) for f in files]
names=['主干','底盘','动力','武装','固定饰件']
boards=['chassis','locomotion','drive','emitter','trim']
physical_count=sum(map(len, slots[:4]))
ornaments=['翼梢','肩饰圆钮','椭圆臂甲','撞肩活塞','盾铰链','肩部探头']
features=[
['鸟喙与盘形天线之间留空','箭头胸舱，两侧长翼后掠','方形面罩、胸前双导轨','单侧撞肩高过头部','双片偏尖盾底、铜簧和青色灯窗','低矮观察穹顶、后腰配重'],
['细长刃面与靴身之间有空隙','每侧一只外露轮，轮辐围出空孔','前足与后跟承重，膝关节前屈','反向后踝、后刺与分趾','闭合履带、轮心与外侧护板','四个分离浮体，下方发光底盘悬空'],
['单只外扩喷口、后缩暗色内腔','左右独立涡轮与侧进气环','中间留空的左右折向喷嘴','开放式风扇罩，叶片绕轴排列','前后错开的短筒、两道尾环','单列窄高储能脊、横向铜箍'],
['单管与悬空瞄环','高低错位的双管，中间留缝','倾斜旋盘嵌在双叉内','长身双轨包住凹进的聚束口','有大缺口的月牙刃','吊架、暗色面板与两排发射口','铜色卷筒、两片钩爪与青色缆线'],
['薄片翼梢带铜边','短圆钮和内陷光学件','连续的椭圆壳面与凸起铜钉','细杆、肩圈和粗筒形成三级直径','环孔贯通，两只独立安装脚','黑色取景框与独立光学镜头']]
use=[
['从侧面保持视线可提前瞄准移动敌机。','从敌人一侧穿到另一侧，松杆急停转身。','主副射交替，让另一侧提前回位。','冲刺右肩擦到敌机时自动出肩击，横向撞开敌机。','正面挡下重击后持 L1 按 X 顶开敌人，或松盾射击。两者共用一次机会；双打宽盾可拦住射向身后队友的弹。','站稳落下配重抗击退，重新起步有延迟。'],
['侧步松杆后仍沿原方向滑出。','沿大弧线滚动提速，急转会掉速。','松杆停在掩体边缘。','在落地窗口再按 B 接一次高跳。','停稳后转身快；反向移动先减速。','离台缓降，按住 L1 加快下落。'],
['短冲后很快可以恢复操作。','落地松开推进并停步，回充更快。','冲刺中横推摇杆可以折向一次。','升空后松开 B，用燃料换短暂停高。','第一次冲刺后再按 B，接出第二拍。','双击并按住 B，连续耗能进入巡航。'],
['点射试探，副射蓄发定身，适合衔接慢起手大招。','主射短连发；副射两发错开，并为自身与附近友机增伤。','主射弧线飞行，副射触壁反弹一次，命中大幅减速。','高速直束；副射三连束施加破甲标记，队友可接高威力攻击。','脱靶后飞回机体；副射给附近友机护盾，割刃滞留后折返。','主射先飞出弹包再展开，贴近可躲；副射两波爆发。','R1 直射钩爪，拉动敌机。轻型被拉得最远，重型更能守住距离。']]

def tag(im,alt,w=420):
    im=im.copy().convert('RGB');im.thumbnail((w,w),Image.Resampling.LANCZOS)
    b=io.BytesIO();im.save(b,'WEBP',quality=85,method=4)
    return '<img loading="lazy" alt="'+alt+'" src="data:image/webp;base64,'+base64.b64encode(b.getvalue()).decode()+'">'

def clay(meshes):
    o=Image.new('RGB',(3*108,108),'#151e22')
    for i,m in enumerate(meshes):
        p=render(m,37,18,104);o.paste(p,(i*108+2,2),p.point(lambda x:255 if x else 0))
    return o

def ref(slot,i):
    if slot == 3 and i == 6:
        return Image.open(refs/'hook-launcher.jpg')
    im=Image.open(refs/(boards[slot]+'-lineup.jpg'));w,h=im.size
    return im.crop((w*(i%3)//3,h*(i//3)//2,w*(i%3+1)//3,h*(i//3+1)//2))

def main():
    a=['''<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>机甲部件 · 参考与回归</title><style>*{box-sizing:border-box}body{margin:0;background:#f4f0e8;color:#203133;font:16px/1.6 system-ui,sans-serif}main{max-width:1240px;margin:auto;padding:28px 4vw 60px}h1{font-size:clamp(32px,6vw,62px);line-height:1.15}h2{border-top:2px solid #345856;padding-top:16px}h3{margin:0}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(335px,100%),1fr));gap:12px}article{background:#fffdf8;padding:14px;border:1px solid #cdd0c2}img{width:100%;height:auto;display:block}figure{margin:.7em 0}figcaption,small{color:#54655e;font-size:13px}nav{position:sticky;top:0;background:#163c3dec;padding:10px;display:flex;flex-wrap:wrap;gap:16px}nav a{color:white}a{color:#195953}table{border-collapse:collapse}td,th{padding:5px 12px;text-align:left;border-bottom:1px solid #ccd1c6}article p{margin:5px 0}summary{cursor:pointer;color:#205d59}section{scroll-margin-top:65px}b{color:#235956}</style><main><small>机甲设计师　／　模型与玩法验收</small><h1>参考、网格与游戏画面</h1>''']
    a+=[f'<p>{physical_count} 件可换部件、6 件固定饰件。各卡片含设计参考和近、中、远三档网格，展开可看 640×480 游戏选件画面。白模按各自轮廓等比缩放。</p>']
    a+=['<nav>'+''.join(f'<a href="#s{i}">{n}</a>' for i,n in enumerate(names))+ '<a href="#moves">大招</a><a href="#data">数据</a></nav>']
    for slot,title in enumerate(names):
        a.append(f'<section id="s{slot}"><h2>{title}</h2><div class="grid">')
        for i in range(len(slots[slot]) if slot<4 else len(trim)):
            idx=sum(map(len,slots[:slot]))+i
            meshes=[m[idx] for m in on] if slot<4 else [m[physical_count+trim[i]] for m in geo]
            title=slots[slot][i]['name'] if slot<4 else slots[0][i]['name']+' · '+ornaments[i]
            shot=shots/f'slot-{slot if slot<4 else 0}-{i}.png'
            a.append('<article><small>'+names[slot]+f'　{i+1:02d}</small><h3>'+title+'</h3><figure>'+tag(ref(slot,i),'设计参考')+'<figcaption>设计参考</figcaption></figure><figure>'+tag(clay(meshes),'近中远网格')+'<figcaption>近　／　中　／　远：'+' ／ '.join(str(len(m)) for m in meshes)+' 三角面'+('，包含固定饰件' if slot==0 else '')+'</figcaption></figure><p><b>辨认点</b>　'+features[slot][i]+'</p>')
            if slot<4:
                a.append('<p><b>操作</b>　'+use[slot][i]+'</p>')
                a.append('<small>'+ '　·　'.join(mode+' 胜/负/平 '+ '/'.join(str(x) for x in scores[(slots[slot][i]['id'],mode)]['wld']) for mode in ['1v1','2v2'])+'</small>')
            else:a.append('<p>随主干固定装配，无独立按键或战斗数值。</p>')
            a.append('<details><summary>看成品装机画面</summary>'+tag(Image.open(shot),'工作台截图',640)+'</details>')
            if slot==0 and i==4:
                a.append('<details><summary>看盾舱专项参考与单挑反击</summary>'+tag(Image.open(refs/'seawall-guard.jpg'),'海堤盾舱姿态参考',900)+tag(Image.open(R/'previews/seawall-push.png'),'盾压命中',640)+'</details>')
            a.append('</article>')
        a.append('</div></section>')
    a.append('<section id="moves"><h2>六种大招</h2><table><tr><th>招式</th><th>起效方式</th><th>1v1 胜／负／平</th><th>2v2 胜／负／平</th></tr>')
    for p in slots[4]:
        a.append('<tr><td>'+p['name']+'</td><td>'+p['effect']+'</td>'+''.join('<td>'+'/'.join(map(str,scores[p['id'],t]['wld']))+'</td>' for t in ['1v1','2v2'])+'</tr>')
    a.append('</table><p>大招改变动作与效果，网格由实体件决定。试招台分别验证预览、实际释放及返回。</p></section><section id="data"><h2>结果与范围</h2>')
    a.append(f'<p>每个候选只更换一个槽位，打三张地图、三种对手、交换出生侧。每项每种模式 18 场，共 {trials["games"]:,} 场；2v2 双方使用相同僚机。结果适用于表中的固定对战配置。</p>')
    maxima=[max(r['iou'][i] for r in pairs) for i in range(3)]
    raw_pairs=json.loads((R/'validation/part-silhouettes.json').read_text())['rawPairs']
    a.append(f'<p>{physical_count+len(trim)} 件独立网格共 {len(raw_pairs)} 对；近景最大重合率为 {raw_pairs[0]["iou"][0]:.1%}。</p>')
    a.append(f'<p>正面、侧面、前斜和后斜的二值投影按各自轮廓等比缩放。{len(pairs)} 对可换实体的最高平均交并比（近／中／远）：'+' ／ '.join(f'{v:.1%}' for v in maxima)+'。</p></section></main></html>')
    out=R/'previews/part-reference-review.html';out.write_text(''.join(a));print(out,out.stat().st_size)
if __name__=='__main__':main()
