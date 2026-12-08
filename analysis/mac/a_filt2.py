import numpy as np, json
from scipy.optimize import least_squares
d = np.load('out/filt/cutoff_sweep.npz'); f = d['f']; P = d['P']; knobs = d['knobs']
Pmax = P[-1]; Pflat = np.mean(Pmax[(f > 150) & (f < 500)])
def hpf2(f, fc=6.5): return (f / np.sqrt(f**2 + fc**2)) ** 4
res = []
for i, k in enumerate(knobs):
    H2 = P[i] / Pflat
    m = (f > 30) & (f < 22000) & (10 * np.log10(H2 + 1e-30) > -75)
    def model(p, ff):
        fc, kk, g, n = p; s = 1j * ff / fc; return np.abs(g / ((1 + s) ** n + kk)) ** 2 * hpf2(ff)
    best = None
    for n in (4.0,):
        r = least_squares(lambda p: 10 * np.log10(model([p[0], p[1], p[2], n], f[m])) - 10 * np.log10(H2[m]), [6.9 * 900 ** k, 0.0, 1.0], bounds=([0.5, -0.9, 0.05], [5e4, 3.9, 20]))
        rn = least_squares(lambda p: 10 * np.log10(model(p, f[m])) - 10 * np.log10(H2[m]), [6.9 * 900 ** k, 0.0, 1.0, 4.0], bounds=([0.5, -0.9, 0.05, 2], [5e4, 3.9, 20, 6]))
    res.append(dict(knob=float(k), disp=float(6.9 * 900 ** k), fc4=float(r.x[0]), k4=float(r.x[1]), g4_db=float(20 * np.log10(r.x[2])), err4=float(np.sqrt(np.mean(r.fun ** 2))),
                    fcn=float(rn.x[0]), kn=float(rn.x[1]), n=float(rn.x[3]), errn=float(np.sqrt(np.mean(rn.fun ** 2))), npts=int(m.sum())))
    print({kk: (round(v, 3) if isinstance(v, float) else v) for kk, v in res[-1].items()})
json.dump(res, open('out/filt/cutoff_fit_abs.json', 'w'), indent=1)