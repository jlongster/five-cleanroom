import numpy as np, json
from scipy.optimize import least_squares
o = np.load('out/filt/open_ref.npz'); f = o['f']; Po = o['P']
def lad(ff, fc, k): s = 1j * ff / fc; return 1 / ((1 + s) ** 4 + k)
def fit(P, fc0, fmax=21000, floor=-80, free_k=True):
    r2 = P / Po; m = (f > 25) & (f < fmax) & (10 * np.log10(r2 + 1e-30) > floor)
    def res(p):
        fc, k, g = p; return 10 * np.log10(np.abs(lad(f[m], fc, k)) ** 2 * g) - 10 * np.log10(r2[m])
    r = least_squares(res, [fc0, 0.1, 1], bounds=([0.5, -0.95, 0.01], [1e5, 4.5, 100]))
    return dict(fc=float(r.x[0]), k=float(r.x[1]), g_db=float(10 * np.log10(r.x[2])), err_db=float(np.sqrt(np.mean(r.fun ** 2))), n=int(m.sum()))
R = {}
d = np.load('out/filt/cutoff_sweep.npz'); rows = []
for i, kn in enumerate(d['knobs']):
    r = fit(d['P'][i], 6.9 * 900 ** kn); r.update(knob=float(kn), disp=float(6.9 * 900 ** kn)); rows.append(r)
    print('cut', round(kn, 3), {k: round(v, 3) for k, v in r.items()})
R['cutoff_res0'] = rows
hc = np.load('out/filt/high_cut.npz'); rows = []
for nom in (6000, 8000, 10000, 12000, 14000, 16000, 20000, 24000):
    r = fit(hc[str(nom)], nom); r.update(nominal=nom); rows.append(r); print('high', nom, {k: round(v, 3) for k, v in r.items()})
R['high_cut'] = rows
rs = np.load('out/filt/res_sweep.npz'); rows = []
for ck in rs['ck']:
    P = rs[f'P_{ck}']
    for j, rk in enumerate(rs['rk']):
        r = fit(P[j], 6.9 * 900 ** ck); r.update(cut_knob=float(ck), res_knob=float(rk))
        # measured peak
        r2 = P[j] / Po; m = (f > 20) & (f < 20000); i = np.argmax(r2[m]); r['peak_f'] = float(f[m][i]); r['peak_db'] = float(10 * np.log10(r2[m][i]))
        lowm = (f > 20) & (f < 6.9 * 900 ** ck / 6); r['passband_db'] = float(10 * np.log10(np.mean(r2[lowm]))) if lowm.sum() > 2 else None
        rows.append(r); print('res', ck, round(rk, 2), {k: (round(v, 3) if isinstance(v, float) else v) for k, v in r.items()})
R['res'] = rows
json.dump(R, open('out/filt/fits.json', 'w'), indent=1)