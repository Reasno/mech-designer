"""Author a timed contact sheet and reel from the weapon-test WebGL frames."""
import json,math,subprocess,sys,tempfile,wave
from pathlib import Path
import numpy as np
from PIL import Image,ImageDraw,ImageFont
R=Path(__file__).resolve().parents[1];raw=Path(sys.argv[1]);out=R/'previews'
data=json.loads((R/'assets/data/parts.json').read_text())['slots'][3]
F=lambda n:ImageFont.truetype(str(R/'assets/fonts/GizletSans-Bold.ttf'),n)
def load(key):return json.loads((raw/key/'frames.json').read_text())
def frame(key,n):return Image.open(raw/key/f'{n:04}.jpg').convert('RGB')
ink='#f6eede';green='#92ddd0';gold='#ddb282';blue='#162c32'
sheet=Image.new('RGB',(1528,90+413*math.ceil(len(data)/3)),blue);d=ImageDraw.Draw(sheet)
d.rectangle((0,0,1528,6),fill=gold);d.text((25,15),'机甲设计师   /   武装试射',font=F(37),fill=ink)
d.text((1197,27),f'ARMORY    /    01 — {len(data):02d}',font=F(24),fill=green)
def chosen(key,k):
    seq=load(key)
    if k==4:return next(i for i,s in enumerate(seq) if s['disc']=='return')+1
    if k==6:return next(i for i,s in enumerate(seq) if s['tether'])
    alt=k in [0,3];born=sorted(set(t for s in seq for w,a,t in s['releases'] if w==k and a==alt))
    offset=[5,5,5,4,0,5][k];target=born[min(len(born)-1,1 if k in (1,3) else 0)]+offset
    return min(range(len(seq)),key=lambda n:abs(seq[n]['tick']-target))
for k,a in enumerate(data):
    key='return' if k==4 else f'arm-{k}';x=24+k%3*500;y=82+k//3*413
    im=frame(key,chosen(key,k)).resize((480,360),Image.Resampling.LANCZOS);sheet.paste(im,(x,y))
    d.text((x,y+367),f'0{k+1}   '+a['name'],font=F(24),fill=ink)
    d.text((x+225,y+372),'A  '+a['main']+'   /   R1  '+a['alt'],font=F(17),fill=green)
sheet.save(out/'league-weapons.jpg',quality=94,subsampling=0)
sequence=['match']+[f'arm-{i}' for i in range(len(data))]+['return','cut'];hz=22050;fps=30
timeline=[];events=[]
for key in sequence:
    seq=load(key);start=seq[0]['tick'];end=seq[-1]['tick'];section=len(timeline)/fps
    seen=set();prev=''
    k=int(key[-1]) if key.startswith('arm-') else None
    for s in seq:
        for id,alt,t in s['releases']:
            e=('s',id,alt,t)
            if t>=start and e not in seen:events.append((section+(t-start)/60,f'emitter-{min(id,5)}',.8 if alt else 1.,.80));seen.add(e)
        for kind,t in s['contacts']:
            e=('h',kind,t)
            if t>=start and e not in seen:events.append((section+(t-start)/60,{'Break':'break','Block':'parry','Parry':'parry'}.get(kind,'contact'),1.,.66));seen.add(e)
        if s['action']=='Melee' and prev!='Melee':events.append((section+(s['tick']-start)/60,'saber',1.,.77))
        prev=s['action']
    n=0
    for t in range(start,end+1,2):
        while n+1<len(seq) and seq[n+1]['tick']<=t:n+=1
        timeline.append((key,n,k,seq[n]))
def wav(name,speed=1.):
    with wave.open(str(R/'assets/audio'/(name+'.wav'))) as w:
        pcm=np.frombuffer(w.readframes(w.getnframes()),dtype='<i2').reshape(-1,w.getnchannels()).mean(axis=1)
        return np.interp(np.arange(0,len(pcm),speed*w.getframerate()/hz),np.arange(len(pcm)),pcm)
with tempfile.TemporaryDirectory() as tmp:
    total=int(hz*len(timeline)/fps);bg=wav('workshop')
    audio=np.resize(bg,total)*.19
    for at,name,speed,vol in events:
        j=round(at*hz);a=wav(name,speed);n=min(len(a),total-j)
        if n>0:audio[j:j+n]+=a[:n]*vol
    fade=int(hz*.12);audio[:fade]*=np.linspace(0,1,fade);audio[-fade:]*=np.linspace(1,0,fade)
    soundtrack=Path(tmp)/'mix.wav'
    with wave.open(str(soundtrack),'wb') as w:w.setparams((1,2,hz,0,'NONE',''));w.writeframes(np.int16(np.clip(audio,-32767,32767)).tobytes())
    cmd=['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s','960x792','-r',str(fps),'-i','pipe:0','-i',str(soundtrack),'-c:v','libx264','-crf','18','-preset','veryfast','-pix_fmt','yuv420p','-c:a','aac','-b:a','96k','-shortest','-movflags','+faststart',str(out/'league-combat.mp4')]
    process=subprocess.Popen(cmd,stdin=subprocess.PIPE)
    for key,n,k,s in timeline:
        im=Image.new('RGB',(960,792),blue);im.paste(frame(key,n).resize((960,720),Image.Resampling.LANCZOS),(0,0));g=ImageDraw.Draw(im);g.rectangle((0,720,960,723),fill=gold)
        if k is not None:title=f'0{k+1}   '+data[k]['name'];cap='A  '+data[k]['main']+'     R1  '+data[k]['alt']
        elif key=='cut':title='近身挥斩';cap='X  近战'
        elif key=='return':title='回旋标';cap='滞留  /  折返'
        else:title='纸盒货港';cap='2v2  /  正赛'
        g.text((24,733),title,font=F(33),fill=ink);g.text((615,741),cap,font=F(22),fill=green)
        process.stdin.write(im.tobytes())
    process.stdin.close();assert process.wait()==0
print(f'{len(timeline)} frames, {len(timeline)/fps:.1f}s, {len(events)} sound cues.')
