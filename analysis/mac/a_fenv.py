import json, numpy as np
L = 2.3106; b = 0.84842
def att(t, T): tau = T / -np.log(1 - 1 / L); return np.clip(L * (1 - np.exp(-np.maximum(t, 0) / tau)), 0, 1)
def rel(t, T, e0=1): lam = 8.46 / T; return e0 / (b + (1 - b) * np.exp(np.clip(lam * np.maximum(t, 0), 0, 700)))
print(json.load(open('out/env/filt.json')))
for seg in ('attack', 'decay', 'release'):
    T = json.load(open(f'out/env/filt_{seg}_traces.json'))
    for k, v in T.items():
        t = np.array(v['t']); e = np.array(v['e']); d = v['display']
        m = (t > 0.02) & (t < 3 * d + 0.1)
        if seg == 'attack': pred = att(t[m], d)
        else: pred = rel(t[m], d)
        mm = (pred > 0.02) & (e[m] > 0.02)
        err = np.sqrt(np.mean((pred[mm] - e[m][mm]) ** 2)) if mm.sum() > 5 else None
        # time to cross 0.5
        i = np.argmax((e[m] >= 0.5) if seg == 'attack' else (e[m] <= 0.5)); t50 = t[m][i]
        ip = np.argmax((pred >= 0.5) if seg == 'attack' else (pred <= 0.5)); t50p = t[m][ip]
        print(seg, k, d, 'rms err vs amp-law', None if err is None else round(err, 4), 't50 meas', round(t50, 4), 'pred', round(t50p, 4))