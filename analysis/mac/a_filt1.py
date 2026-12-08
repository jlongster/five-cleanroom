import numpy as np, json
from scipy.optimize import least_squares
d = np.load('out/filt/cutoff_sweep.npz'); f = d['f']; P = d['P']; knobs = d['knobs']
Pmax = P[-1]
fc_disp = 6.9 * 900 ** knobs
# Hmax: model the max-setting response itself: assume 4-pole ladder at 6205 Hz (self-osc freq) with k0
def Hladder(f, fc, k, n=4):
    s = 1j * f / fc; return 1 / ((1 + s) ** n + k)
res = []
m_all = (f > 20) & (f < 20000)
for i, k in enumerate(knobs[:-1]):
    ratio = P[i] / Pmax
    fc0 = fc_disp[i]
    m = m_all & (10 * np.log10(ratio + 1e-30) > -70)
    def resid(p):
        fc, kk, g = p
        Hm = np.abs(Hladder(f[m], fc, kk) / Hladder(f[m], 6205, kk)) ** 2 * g
        return 10 * np.log10(Hm) - 10 * np.log10(ratio[m])
    r = least_squares(resid, [fc0, 0.0, 1.0], bounds=([0.1, -0.99, 0.01], [3e4, 3.9, 100]))
    res.append(dict(knob=float(k), disp=float(fc0), fc=float(r.x[0]), k=float(r.x[1]), g_db=float(10 * np.log10(r.x[2])), err_db=float(np.sqrt(np.mean(r.fun ** 2))), npts=int(m.sum())))
    print(res[-1])
json.dump(res, open('out/filt/cutoff_fit.json', 'w'), indent=1)