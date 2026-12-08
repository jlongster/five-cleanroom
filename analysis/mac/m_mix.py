"""Mixer + noise measurements."""
from five import *
import json, os
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
os.makedirs('out/mix', exist_ok=True)
h = Host(); R = {}
def nf(n, tune=440.0): return tune * 2 ** ((n - 69) / 12)
def seg(a, t0, t1, ch=0): return a[ch, int(t0 * SR):int(t1 * SR)]
N0 = dict(sawon1=0, vco_1_level=0, noise_level=1)
# noise spectrum (filter fully open = max)
h.init(**N0); a = h.note(60, 100, 0.05, 8.0, 0.05); x = seg(a, 0.5, 8.0)
f, P = psd(x, nper=16384)
R['noise'] = dict(rms=rms(x), peak=float(np.abs(x).max()), dc=float(x.mean()), LR_corr=float(np.corrcoef(seg(a, .5, 8, 0), seg(a, .5, 8, 1))[0, 1]))
# distribution
hist, edges = np.histogram(x / x.std(), bins=41, range=(-5, 5), density=True)
R['noise']['hist'] = dict(edges=edges.tolist(), dens=hist.tolist())
from scipy.stats import kurtosis, skew
R['noise']['kurtosis'] = float(kurtosis(x)); R['noise']['skew'] = float(skew(x))
# octave-band PSD table
bands = [20, 40, 80, 160, 315, 630, 1250, 2500, 5000, 10000, 16000, 20000]
Pd = 10 * np.log10(P + 1e-30)
ref = np.interp(1000, f, Pd)
R['noise']['psd_db_rel_1k'] = {str(b): float(np.mean(Pd[(f > b / 1.12) & (f < b * 1.12)]) - ref) for b in bands}
m = (f > 100) & (f < 3000); sl = np.polyfit(np.log2(f[m]), Pd[m], 1)[0]
R['noise']['slope_db_per_oct_100_3k'] = float(sl)
np.save('out/mix/noise_psd.npy', np.c_[f, P])
print('noise', {k: v for k, v in R['noise'].items() if k != 'hist'})
# second render: different?
h.init(**N0); b = h.note(60, 100, 0.05, 1.0, 0.05)
R['noise']['repeat_identical'] = bool(np.allclose(a[:, :len(b[0]) - 3000], b[:, :len(b[0]) - 3000]))
# noise level curve
rows = []
for k in np.linspace(0, 1, 11):
    h.init(sawon1=0, vco_1_level=0, noise_level=k); a = h.note(60, 100, 0.05, 1.5, 0.05)
    rows.append(dict(knob=float(k), display=h.get('noise_level'), rms=rms(seg(a, 0.3, 1.5))))
R['noise_level'] = rows; print([(r['display'], round(r['rms'], 4)) for r in rows])
# summing: A saw + B saw (incommensurate) + noise; compare rms to separate
def r_cfg(**c):
    h.init(**c); a = h.note(48, 100, 0.05, 3.0, 0.05); return seg(a, 0.3, 3.0)
xa = r_cfg(vco_1_level=1); xb = r_cfg(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1, vco_2_frequency_semitones=(7.37 + 24) / 60)
xab = r_cfg(vco_1_level=1, vco_2_level=1, vco_2_saw=1, vco_2_frequency_semitones=(7.37 + 24) / 60)
xn = r_cfg(sawon1=0, vco_1_level=0, noise_level=1)
xall = r_cfg(vco_1_level=1, vco_2_level=1, vco_2_saw=1, vco_2_frequency_semitones=(7.37 + 24) / 60, noise_level=1)
R['sum'] = dict(rmsA=rms(xa), rmsB=rms(xb), rmsAB=rms(xab), expectedAB=float(np.hypot(rms(xa), rms(xb))), rmsN=rms(xn),
                rmsAll=rms(xall), expectedAll=float(np.sqrt(rms(xa) ** 2 + rms(xb) ** 2 + rms(xn) ** 2)), peakAll=float(np.abs(xall).max()))
# intermod search: AB spectrum energy outside the A and B harmonic series
fa = f0_precise(xa, guess=nf(48)); fb = f0_precise(xb)
Nn = len(xab); X = np.abs(np.fft.rfft(xab * np.blackman(Nn))) ** 2; fr = np.fft.rfftfreq(Nn, 1 / SR)
mk = np.zeros_like(X, bool)
for k in range(1, 400):
    mk |= np.abs(fr - k * fa) < 3; mk |= np.abs(fr - k * fb) < 3
mk |= fr < 10
R['sum']['intermod_db'] = float(10 * np.log10(X[~mk].sum() / X[mk].sum()))
print('sum', R['sum'])
fig, ax = plt.subplots(figsize=(9, 4)); ax.semilogx(f[1:], Pd[1:] - ref); ax.set_xlabel('Hz'); ax.set_ylabel('dB rel 1 kHz'); ax.grid(alpha=.3, which='both')
ax.set_title('Noise PSD (noise level 10, filter at max, resonance 0)'); plt.savefig('out/plots/noise_psd.png', dpi=90); plt.close()
json.dump(R, open('out/mix/mix.json', 'w'), indent=1, default=float)