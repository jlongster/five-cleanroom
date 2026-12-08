from five import *
import json
from m_mod_helpers import inst_freq_saw
h = Host(); R = json.load(open('out/q6_q8.json'))
def nf(n): return 440 * 2 ** ((n - 69) / 12)
# Q8: saw polarity
tr = R['q8']['saw_trace']; t = np.array(tr['t']); s = np.array(tr['semis'])
d = np.diff(s); print('saw PM trace: biggest jumps', np.round(np.sort(d)[:3], 2), np.round(np.sort(d)[-3:], 2), 'median step', np.median(d))
# pulse: which part is high relative to B's saw? measure with B saw+pulse already consistent; skip
# Q7 cleaner pitch tracking with low cutoff so the fundamental dominates
q7 = {}
for leg in (0, 1):
    for gl in (0.0, 0.8):
        h.init(unison=1, detune=0.0, legato=leg, glide_s=gl, filter_frequency_hz=0.45)
        a = h.render([(0.05, 'on', 48, 100), (2.0, 'on', 60, 100), (4.0, 'off', 60), (6.5, 'off', 48)], 6.7)
        ts = np.arange(1.6, 5.4, 0.05); pts = []
        for t0 in ts:
            x = a[0, int(t0 * SR):int((t0 + 0.04) * SR)]
            X = np.abs(np.fft.rfft(x * np.hanning(len(x)), 32 * len(x))); fr = np.fft.rfftfreq(32 * len(x), 1 / SR)
            mm = (fr > 100) & (fr < 300); pts.append(round(float(69 + 12 * np.log2(fr[mm][np.argmax(X[mm])] / 440)), 2))
        q7[f'leg{leg}_gl{gl}'] = dict(t=[round(float(v + 0.02), 3) for v in ts], note=pts)
        print('Q7', leg, gl, 'glide display', h.get('glide_s'), list(zip([round(v + .02, 2) for v in ts[::2]], pts[::2])))
R['q7_pitch_lowpassed'] = q7
json.dump(R, open('out/q6_q8.json', 'w'), indent=1)