"""Make a contact sheet and a real-time reel from the technique browser run."""
from pathlib import Path
import json,sys,subprocess,tempfile,wave
from PIL import Image,ImageDraw,ImageFont
import numpy as np
R=Path(__file__).resolve().parents[1];raw=Path(sys.argv[1]);out=R/'previews'
F=lambda n:ImageFont.truetype(str(R/'assets/fonts/GizletSans-Bold.ttf'),n)
names=[q['name'] for q in json.loads((R/'assets/data/parts.json').read_text())['slots'][4]]
captions=['正面扇扫 · 截断飞弹','三燕齐发 · 解除追踪','定位标线 · 贯穿命中','锁定落点 · 印记冲击','展开穹顶 · 全队护盾','解热回充 · 连射超频']

sheet=Image.new('RGB',(1512,908),'#183230');d=ImageDraw.Draw(sheet)
d.rectangle((0,0,1512,6),fill='#c99266');d.text((27,16),'机甲设计师   /   六式战技',font=F(36),fill='#faebce')
d.text((1114,30),'SIGNATURE SERIES   /   06',font=F(23),fill='#c7b795')
for i,n in enumerate(names):
    x=24+492*(i%3);y=77+412*(i//3)
    s=Image.open(raw/f'tech-{i}.jpg').convert('RGB').resize((478,358),Image.Resampling.LANCZOS)
    sheet.paste(s,(x,y)); d.text((x+2,y+367),f'0{i+1}   {n}',font=F(24),fill='#f3e3c5')
    d.text((x+211,y+374),captions[i],font=F(16),fill='#b8c9bc')
sheet.save(out/'duel-art-sheet.jpg',quality=94,subsampling=0)
fps=30;hz=22050;video=[];events=[]
for k in ['match',0,1,2,3,4,5]:
    folder=raw/f'motion-{k}';t=json.loads((folder/'timing.json').read_text());frames=sorted(folder.glob('*.jpg'))
    assert len(frames)==len(t) and len(t)>4
    start=t[0]['tick'];count=max(1,round((t[-1]['tick']-start+4)*fps/60));base=len(video);j=0
    seen=False
    for f in range(count):
        while j+1<len(t) and t[j+1]['tick']<=start+f*60/fps:j+=1
        if not seen and t[j]['cast'] and t[j]['cast']['fired']:
            events.append(((base+f)/fps,t[j]['cast']['id']));seen=True
        video.append((frames[j],k))
with tempfile.TemporaryDirectory(prefix='duel-reel-') as tmp:
    snd=np.zeros(int(hz*(len(video)/fps+.1)),dtype=np.float32)
    for when,k in events:
        with wave.open(str(R/f'assets/audio/signature-{k}.wav')) as w: a=np.frombuffer(w.readframes(w.getnframes()),dtype='<i2')
        at=round(when*hz);n=min(len(a),len(snd)-at);snd[at:at+n]+=a[:n]*.82
    wav=Path(tmp)/'signatures.wav'
    with wave.open(str(wav),'wb') as w:w.setparams((1,2,hz,0,'NONE',''));w.writeframes(np.clip(snd,-32768,32767).astype('<i2').tobytes())
    dest=out/'duel-gameplay.mp4'
    cmd=['ffmpeg','-y','-hide_banner','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s','960x786','-r',str(fps),'-i','pipe:0','-i',str(wav),'-c:v','libx264','-pix_fmt','yuv420p','-crf','18','-preset','veryfast','-c:a','aac','-b:a','96k','-shortest','-movflags','+faststart',str(dest)]
    enc=subprocess.Popen(cmd,stdin=subprocess.PIPE);last=None
    for file,k in video:
        if file!=last:
            frame=Image.new('RGB',(960,786),'#193532');frame.paste(Image.open(file).resize((960,720),Image.Resampling.LANCZOS),(0,0))
            dd=ImageDraw.Draw(frame);dd.rectangle((0,720,960,723),fill='#c29b70')
            title='纸盒货港  /  双机协作' if k=='match' else f'0{k+1}   {names[k]}'
            desc='竞技场 · 对战实录' if k=='match' else captions[k]
            dd.text((23,733),title,font=F(31),fill='#f5ead6');dd.text((625,742),desc,font=F(22),fill='#c7c8a9')
            pic=frame.tobytes();last=file
        enc.stdin.write(pic)
    enc.stdin.close();assert enc.wait()==0
print('Captured frames:',len(video),'duration',round(len(video)/fps,2),'release cues',len(events))
