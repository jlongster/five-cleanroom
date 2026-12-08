from five import *
from scipy.signal import hilbert
from scipy.ndimage import uniform_filter1d
h = Host()
def nf(n): return 440 * 2 ** ((n - 69) / 12)
for mw in (0.1, 0.2, 0.3):
    h.init(sawon1=0, vco_1_square=1, mw_lfo_vco_1_pulse_width_modulation=1, mod_wheel=mw, lfo_rate_unsynced_hz=0.45)
    a = h.note(60, 100, 0.05, 4.0, 0.05); x = a[0]; per = int(round(SR / nf(60))); n = len(x) // per
    duty = [float(np.mean(x[i * per:(i + 1) * per] > 0.5 * (x[i * per:(i + 1) * per].max() + x[i * per:(i + 1) * per].min()))) for i in range(n)]
    print('lfo->pw wheel', mw, round(min(duty[30:]), 3), round(max(duty[30:]), 3))
for mw in (0.1, 0.25, 0.5):
    h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.6, filter_resonance=1.0, filter_lfo_modulation=1, mod_wheel=mw, lfo_rate_unsynced_hz=0.45)
    a = h.note(60, 100, 0.05, 6.0, 0.05)
    y = hilbert(a[0] - a[0].mean()); ph = np.unwrap(np.angle(y)); f = uniform_filter1d(np.gradient(ph) * SR / 2 / np.pi, 960)[int(1 * SR):int(6 * SR)]
    print('lfo->filter wheel', mw, 'oct min/max rel 408.7', round(np.log2(f.min() / 408.74), 3), round(np.log2(f.max() / 408.74), 3))
# LFO -> osc B freq equals A?
from m_mod_helpers import inst_freq_saw
h.init(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1, mw_lfo_vco_2_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.55)
a = h.note(72, 100, 0.05, 3.0, 0.05); tm, fr = inst_freq_saw(a[0]); st = 12 * np.log2(fr / nf(72)); print('lfo->B', st[tm > .3].min(), st[tm > .3].max())
# LFO phase: free-running or reset at note-on? notes at different times in one render
h.init(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.45)
a = h.render([(0.05, 'on', 72, 100), (0.5, 'off', 72), (0.83, 'on', 72, 100), (1.3, 'off', 72), (1.97, 'on', 72, 100), (2.5, 'off', 72)], 2.6)
tm, fr = inst_freq_saw(a[0]); st = 12 * np.log2(fr / nf(72))
for t0 in (0.05, 0.83, 1.97):
    m = (tm > t0 + 0.004) & (tm < t0 + 0.02); print('lfo value at onset', t0, np.round(st[m][:2], 2))