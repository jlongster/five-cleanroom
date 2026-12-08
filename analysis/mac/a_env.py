import json, numpy as np
from scipy.optimize import least_squares
for name in ('decay', 'release'):
    T = json.load(open(f'out/env/amp_{name}_traces.json'))
    print(name)
    for k, v in T.items():
        t = np.array(v['t']); e = np.array(v['e'])
        m = (t > 0) & (e > 1e-4) & (e < 0.999)
        t = t[m]; e = e[m]
        if len(t) < 20: continue
        # model A: pure exp from t0: e = exp(-(t-t0)/tau)
        # model B: exp(-t/tau)*(1+t/tau)  (2 cascaded 1-pole)
        # model C: 1-pole exp passing through 1-pole smoother with tau2
        def mB(p): tau, t0 = p; x = np.maximum(t - t0, 0) / tau; return np.exp(-x) * (1 + x)
        def mC(p):
            tau, tau2, t0 = p; x = np.maximum(t - t0, 0)
            if abs(tau - tau2) < 1e-9 * tau: tau2 *= 1.0001
            return (tau * np.exp(-x / tau) - tau2 * np.exp(-x / tau2)) / (tau - tau2)
        def mA(p): tau, t0 = p; return np.exp(-np.maximum(t - t0, 0) / tau)
        res = {}
        lt = np.log(e)
        g = t[np.argmin(np.abs(e - 0.1))] / 3
        for nm, f, p0 in (('A', mA, [g, 0]), ('B', mB, [g / 1.5, 0]), ('C', mC, [g, g / 3, 0])):
            r = least_squares(lambda p: np.log(np.maximum(f(p), 1e-12)) - lt, p0, bounds=([1e-5] * (len(p0) - 1) + [-1], [1e3] * (len(p0) - 1) + [1]))
            res[nm] = (np.round(r.x, 5).tolist(), round(float(np.sqrt(np.mean(r.fun ** 2)) * 8.686), 3))
        print(k, res)