import pedalboard, json, numpy as np, time
p = pedalboard.load_plugin("/Library/Audio/Plug-Ins/VST3/Prophet-5 V.vst3")
from mido import Message
p([Message('note_on',note=60,velocity=100,time=0.0)], duration=0.1, sample_rate=48000, num_channels=2)
keys=[k for k in p.parameters if not k.startswith(('fx','vst_','mpe_','hardware'))]+[k for k in p.parameters if k.startswith('fx') and ('bypass' in k or 'dry_wet' in k)]
maps={}
t=time.time()
for k in keys:
    v=p.parameters[k]; orig=v.raw_value
    N=201 if v.num_steps>1000 else max(v.num_steps,2)
    xs=np.linspace(0,1,N); tab=[]
    for x in xs:
        v.raw_value=float(x); tab.append([float(x), v.string_value, float(v.raw_value)])
    v.raw_value=orig
    maps[k]=dict(name=v.name,label=v.label,num_steps=v.num_steps,default_raw=orig,table=tab)
json.dump(maps,open('param_maps.json','w'),indent=0)
print(time.time()-t, len(maps))
try:
    st=p.raw_state; print('raw_state len', len(st))
except Exception as e: print('no raw_state', e)