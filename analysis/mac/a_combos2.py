import json, numpy as np
C = json.load(open('out/osc/combos_raw.json'))
def edge(w):
    d = np.diff(np.r_[w, w[0]]); return int(np.argmin(d))
out = {}
for n, c in C.items():
    c = {k: np.array(v) for k, v in c.items()}; N = len(c['saw'])
    saw = np.roll(c['saw'], -edge(c['saw']))
    def bestshift(combo, comp):
        w = np.roll(c[combo], -edge(c[combo])); best = None
        for s in range(N):
            p1 = np.roll(c[comp], -s); A = np.c_[saw, p1, np.ones(N)]
            coef, *_ = np.linalg.lstsq(A, w, rcond=None); r = np.sqrt(np.mean((A @ coef - w) ** 2))
            if best is None or r < best[0]: best = (r, s, coef)
        return best
    rt, st, ct = bestshift('saw_tri', 'tri'); rp, sp, cp = bestshift('saw_pulse', 'pulse')
    tri = np.roll(c['tri'], -st) * np.sign(ct[1]); pul = np.roll(c['pulse'], -sp) * np.sign(cp[1])
    # where are things in the saw-edge frame
    d = np.diff(np.r_[pul, pul[0]])
    info = dict(tri_max_phase=float(np.argmax(tri) / N), tri_min_phase=float(np.argmin(tri) / N),
                pulse_rise_phase=float(np.argmax(d) / N), pulse_fall_phase=float(np.argmin(d) / N),
                saw_max_phase=float(np.argmax(saw) / N), saw_min_phase=float(np.argmin(saw) / N))
    w3 = np.roll(c['saw_tri_pulse'], -edge(c['saw_tri_pulse']))
    A = np.c_[saw, tri, pul, np.ones(N)]; k3, *_ = np.linalg.lstsq(A, w3, rcond=None); r3 = np.sqrt(np.mean((A @ k3 - w3) ** 2))
    # tri+pulse has no saw edge: align by search over shift of the combo
    best = None
    for s in range(N):
        w2 = np.roll(c['tri_pulse'], -s); A2 = np.c_[tri, pul, np.ones(N)]; k2, *_ = np.linalg.lstsq(A2, w2, rcond=None)
        r2 = np.sqrt(np.mean((A2 @ k2 - w2) ** 2))
        if best is None or r2 < best[0]: best = (r2, s, k2)
    info.update(saw_tri=dict(w_saw=float(ct[0]), w_tri=float(abs(ct[1])), rms_err=float(rt)),
                saw_pulse=dict(w_saw=float(cp[0]), w_pulse=float(abs(cp[1])), rms_err=float(rp)),
                saw_tri_pulse=dict(w_saw=float(k3[0]), w_tri=float(k3[1]), w_pulse=float(k3[2]), rms_err=float(r3)),
                tri_pulse=dict(w_tri=float(best[2][0]), w_pulse=float(best[2][1]), rms_err=float(best[0])))
    out[n] = info; print(n, json.dumps(info))
    np.save(f'out/osc/aligned_{n}.npy', np.c_[saw, tri, pul])
json.dump(out, open('out/osc/combos_fit.json', 'w'), indent=1)