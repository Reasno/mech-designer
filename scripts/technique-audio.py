"""Short original score accents, triggered at the release tick, not during windup."""
from pathlib import Path
import numpy as np, wave
out=Path(__file__).resolve().parents[1]/'assets/audio'
hz=22050; rng=np.random.default_rng(149)
for i,du in enumerate((.47,.49,.55,.62,.70,.58)):
    t=np.arange(round(du*hz))/hz
    def note(start,f,end,decay,gain):
        u=np.maximum(0,t-start); phase=2*np.pi*(f*u+(end-f)*u*u/(2*du))
        return gain*np.sin(phase)*np.exp(-u*decay)*np.minimum(1,u/.008)
    if i==0:s=note(0,370,95,8,.47)+note(.045,670,180,12,.23)
    elif i==1:s=sum(note(j*.085,780+j*110,450,22,.47) for j in range(3))
    elif i==2:s=note(0,570,170,6,.44)+note(0,856,255,8,.21)+note(.024,120,75,7,.3)
    elif i==3:s=note(0,118,53,6,.72)+note(.027,652,130,16,.29)
    elif i==4:s=sum(note(j*.034,f,f*.99,5+j,.34) for j,f in enumerate([294,441,587,735]))
    else:s=sum(note(j*.06,170+j*48,340+j*72,10,.31) for j in range(5))
    noise=rng.normal(0,1,len(t));s+=.09*(noise-np.roll(noise,1))*np.exp(-t*25)*np.minimum(1,t/.007)
    s*=np.minimum(1,(du-t)/.04)
    pcm=(s/np.maximum(1,np.max(np.abs(s)))*21500).astype('<i2')
    with wave.open(str(out/f'signature-{i}.wav'),'wb') as w:w.setparams((1,2,hz,0,'NONE',''));w.writeframes(pcm.tobytes())
