import pedalboard, sys, json, numpy as np
from mido import Message
p = pedalboard.load_plugin("/Library/Audio/Plug-Ins/VST3/Prophet-5 V.vst3")
sr=48000
msgs=[Message('note_on',note=60,velocity=100,time=0.1), Message('note_off',note=60,velocity=0,time=1.1)]
a=p(msgs, duration=2.0, sample_rate=sr, num_channels=2, buffer_size=512)
print(a.shape, np.abs(a).max(), np.sqrt((a**2).mean()))
for k,v in p.parameters.items():
    if k.startswith('fx'): continue
    print(k, '|', v.raw_value, '|', v.string_value)
np.save("first_c.npy", a)