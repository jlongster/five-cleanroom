import json, numpy as np
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
S = json.load(open('out/mod/lfo_shapes.json'))
fig, axs = plt.subplots(2, 3, figsize=(15, 7))
for ax, nm in zip(axs.flat, ['toggle_tri', 'toggle_ramp', 'toggle_square', 'toggle_tri+square', 'toggle_all', 'toggle_none']):
    v = S[nm]; t = np.array(v['t']); s = np.array(v['semis']); ax.plot(t, s); ax.set_title(f'LFO {nm[7:]} -> Osc A freq, wheel=1, 1.27 Hz'); ax.set_xlabel('s'); ax.set_ylabel('semitones'); ax.grid(alpha=.3)
plt.tight_layout(); plt.savefig('out/plots/lfo_shapes.png', dpi=80)
# convert to Hz-ratio to check linear FM vs exponential
v = S['toggle_tri']; s = np.array(v['semis']); r = 2 ** (s / 12)
print('tri semis min/max', s.min(), s.max(), 'ratio min/max', r.min(), r.max(), 'ratio mid', (r.min() + r.max()) / 2)