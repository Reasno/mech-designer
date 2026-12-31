"""Synthesize the six short emitter voices, blade pass and guard chime."""
from pathlib import Path
import wave,numpy as np
d=Path(__file__).resolve().parents[1]/'assets/audio';hz=22050
for k,(name,du,f,end,grain) in enumerate([
    ('emitter-0',.20,1450,300,.06),('emitter-1',.09,480,105,.23),('emitter-2',.29,720,380,.07),
    ('emitter-3',.31,1260,135,.12),('emitter-4',.32,640,320,.06),('emitter-5',.23,425,76,.23),
    ('saber',.27,530,100,.30),('parry',.36,1260,1150,.04)]):
    t=np.arange(int(hz*du))/hz;u=t/du
    phase=2*np.pi*(end*t+(f-end)*du*(1-np.exp(-4*u))/4)
    base=np.sin(phase)+.28*np.sin(phase*(1.5 if k in [2,4,7] else 2.))
    if k in [2,4]:base*=.68+.32*np.cos(2*np.pi*t*(20 if k==2 else 13))
    if k==5:base+=.35*np.sin(2*np.pi*(91*t-72*t*t))
    if k==7:base+=.42*np.sin(phase*2.72)
    noise=np.random.default_rng(913+k).normal(0,1,len(t));noise=np.convolve(noise,[.2,.4,.3,.1],mode='same')
    s=(base*.45+noise*grain)*np.exp(-4*u)*np.minimum(1,t/.005)*np.minimum(1,(du-t)/.025)
    if k<6:
        # The initial actuator clicks before the lower housing resonates.
        click=np.diff(noise,prepend=0)*np.exp(-t/.012)
        body=np.sin(2*np.pi*(95+12*k)*t)*np.exp(-t/.074)
        steel=np.sin(2*np.pi*(1640+173*k)*t)*np.exp(-t/.038)
        s+=(.24*click+.22*body+.13*steel)*np.minimum(1,t/.0015)*np.minimum(1,(du-t)/.025)
    with wave.open(str(d/(name+'.wav')),'wb') as w:
        w.setparams((1,2,hz,0,'NONE',''));w.writeframes(np.int16(np.clip(s,-1,1)*22600).tobytes())

for name,duration in [('flyby',.24),('surface-ping',.28)]:
    t=np.arange(round(hz*duration))/hz
    if name=='flyby':
        sweep=2*np.pi*(1900*t-2550*t*t)
        air=np.random.default_rng(721).normal(0,1,len(t))
        signal=(.31*np.sin(sweep)+.17*np.diff(air,prepend=0))*np.sin(np.pi*t/duration)**2
    else:
        signal=sum(g*np.sin(2*np.pi*f*t)*np.exp(-t/tau)
                   for f,g,tau in [(770,.48,.085),(1880,.26,.052),(3020,.18,.025)])
        signal*=np.minimum(1,t/.002)*np.minimum(1,(duration-t)/.020)
    with wave.open(str(d/(name+'.wav')),'wb') as w:
        w.setparams((1,2,hz,0,'NONE',''))
        w.writeframes(np.int16(np.clip(signal,-.95,.95)*24000).tobytes())
