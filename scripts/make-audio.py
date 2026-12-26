from pathlib import Path
import math, wave, struct
out=Path(__file__).resolve().parents[1]/'assets/audio';out.mkdir(parents=True,exist_ok=True)
def wav(name,t,fn):
    hz=22050
    with wave.open(str(out/(name+'.wav')),'wb') as w:
        w.setparams((1,2,hz,0,'NONE',''))
        w.writeframes(b''.join(struct.pack('<h',round(max(-1,min(1,fn(i/hz)))*22000)) for i in range(round(t*hz))))
for name,f,du,slope in [('tick',660,.08,220),('pulse',490,.13,-360),('contact',178,.15,-240),('skill',360,.28,820),('break',110,.36,-160)]:
    wav(name,du,lambda t,f=f,du=du,slope=slope:math.sin(2*math.pi*(f*t+slope*t*t))*math.exp(-5*t/du)*min(1,t/.005)*.72)
notes=[45,52,57,60,52,55,62,64,48,55,60,64,55,59,62,67]
def song(t):
    n=int(t/.38);q=t%.38;f=440*2**((notes[n%16]-69)/12);env=min(1,q/.012)*math.exp(-q*10)
    return env*(.22*math.sin(2*math.pi*f*q)+.06*math.sin(4*math.pi*f*q))+.08*math.sin(2*math.pi*(f/2)*q)*math.exp(-q*16)
wav('workshop',.38*16,song)
