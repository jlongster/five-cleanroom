import json, numpy as np
from scipy.optimize import least_squares
out = {}
def logistic(p, t):
    lam, b, t0 = p; x = np.clip(lam * (t - t0), 0, 700); return 1 / (b + (1 - b) * np.exp(x))
for name in ('decay', 'release'):
    T = json.load(open(f'out/env/amp_{name}_traces.json')); rows = []
    for k, v in T.items():
        t = np.array(v['t']); e = np.array(v['e']); m = (t > -0.002) & (e > 3e-4)
        t = t[m]; e = e[m]
        i10 = np.argmax(e < 0.1); g = 4.1 / max(t[i10], 1e-4)
        r = least_squares(lambda p: np.log(logistic(p, t)) - np.log(e), [g, 0.86, 0], bounds=([1e-4, 0, -0.01], [1e5, 0.999, 0.05]))
        err = float(np.sqrt(np.mean(r.fun ** 2)) * 8.686)
        rows.append(dict(knob=float(k), lam=float(r.x[0]), tau=float(1 / r.x[0]), b=float(r.x[1]), t0=float(r.x[2]), rms_err_db=err))
        print(name, k, np.round(r.x, 5), round(err, 3))
    out[name] = rows
# attack: e = L*(1-exp(-(t-t0)/tau)) until e reaches 1
T = json.load(open('out/env/amp_attack_traces.json')); rows = []
for k, v in T.items():
    t = np.array(v['t']); e = np.array(v['e'])
    i1 = np.argmax(e >= 0.995); m = (t > -0.001) & (np.arange(len(t)) < i1) & (e > 0.003)
    tt = t[m]; ee = e[m]
    if len(tt) < 10: print('attack', k, 'too few'); continue
    f = lambda p: p[0] * (1 - np.exp(-np.maximum(tt - p[2], 0) / p[1])) - ee
    r = least_squares(f, [2.3, tt[-1] / 0.56, 0], bounds=([1.0001, 1e-6, -0.01], [50, 1e4, 0.05]))
    rows.append(dict(knob=float(k), L=float(r.x[0]), tau=float(r.x[1]), t0=float(r.x[2]), t_end=float(r.x[1] * -np.log(1 - 1 / r.x[0]) + r.x[2]), rms_err=float(np.sqrt(np.mean(r.fun ** 2)))))
    print('attack', k, rows[-1])
out['attack'] = rows
json.dump(out, open('out/env/amp_fits.json', 'w'), indent=1)