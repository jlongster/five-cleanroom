import json, numpy as np
C = json.load(open('out/osc/combos_raw.json'))
def edge(w):
    d = np.diff(np.r_[w, w[0]]); return int(np.argmin(d))
def alt(w):  # rising edge
    d = np.diff(np.r_[w, w[0]]); return int(np.argmax(d))
for n, c in C.items():
    c = {k: np.array(v) for k, v in c.items()}
    N = len(c['saw'])
    saw = np.roll(c['saw'], -edge(c['saw']))
    for combo, parts in [('saw_tri', ['tri']), ('saw_pulse', ['pulse']), ('saw_tri_pulse', ['tri', 'pulse'])]:
        w = np.roll(c[combo], -edge(c[combo]))
        best = None
        comps = [c[p] for p in parts]
        shifts = range(N) if len(parts) == 1 else None
        if len(parts) == 1:
            for s in range(0, N, 1):
                p1 = np.roll(comps[0], -s)
                A = np.c_[saw, p1, np.ones(N)]
                coef, res, *_ = np.linalg.lstsq(A, w, rcond=None)
                r = np.sqrt(np.mean((A @ coef - w) ** 2))
                if best is None or r < best[0]: best = (r, s, coef)
            p1 = np.roll(comps[0], -best[1])
            mx = np.maximum(saw, p1); A = np.c_[mx, np.ones(N)]; cm, *_ = np.linalg.lstsq(A, w, rcond=None)
            rm = np.sqrt(np.mean((A @ cm - w) ** 2))
            print(n, combo, 'linear rms err', round(best[0], 4), 'coef saw,other,dc', np.round(best[2], 3), '| max() err', round(rm, 4), np.round(cm, 3), 'sig rms', round(np.std(w), 3))
            np.save(f'out/osc/combo_{n}_{combo}.npy', np.c_[saw, p1, w])