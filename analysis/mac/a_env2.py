import json, numpy as np
T = json.load(open('out/env/amp_release_traces.json'))
for k in ('0.60', '0.75'):
    v = T[k]; t = np.array(v['t']); e = np.array(v['e']); m = t > -0.01; t = t[m]; e = e[m]
    le = np.log(np.maximum(e, 1e-9)); r = -np.gradient(le, t)
    late = np.median(r[(e < 0.01) & (e > 1e-4)])
    print(k, 'late rate', late, 'tau', 1 / late)
    for lvl in (0.999, 0.99, 0.97, 0.9, 0.8, 0.7, 0.5, 0.3, 0.2, 0.1, 0.05, 0.02, 0.01, 0.003, 0.001):
        i = np.argmax(e < lvl); print(f'  e={lvl:<6} t*rate={t[i]*late:.3f}  rate/late={r[i]/late:.3f}')