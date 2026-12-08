from five import *
h = Host()
def track(x, t0, t1, win=0.03, hop=0.005):
    out = []
    for t in np.arange(t0, t1, hop):
        seg = x[int(t * SR):int((t + win) * SR)]
        if rms(seg) < 1e-3: out.append((t + win / 2, np.nan)); continue
        out.append((t + win / 2, 69 + 12 * np.log2(f0_zc(seg) / 440)))
    return np.array(out)
def run(cfg, ev, T, t0=0.6):
    h.init(**cfg); a = h.render(ev, T); tr = track(a[0], 0.3, T - 0.1); tt = tr[:, 0] - t0; ss = tr[:, 1]
    return tt, ss
for iv in (6, 12, 24):
    tt, ss = run(dict(glide_s=0.8), [(0.05, 'on', 48, 100), (0.5, 'off', 48), (0.6, 'on', 48 + iv, 100), (2.5, 'off', 48 + iv)], 2.6)
    m = (tt > 0) & ~np.isnan(ss); print('poly_sep iv', iv, 't50', tt[m][np.argmax(ss[m] >= 48 + iv / 2)], 't90', tt[m][np.argmax(ss[m] >= 48 + .9 * iv)], 'start', ss[m][:2])
for name, cfg, ev in (('unison_sep', dict(glide_s=0.8, unison=1, detune=0), [(0.05, 'on', 48, 100), (0.5, 'off', 48), (0.6, 'on', 60, 100), (2.5, 'off', 60)]),
                      ('unison_overlap', dict(glide_s=0.8, unison=1, detune=0), [(0.05, 'on', 48, 100), (0.6, 'on', 60, 100), (2.5, 'off', 60), (2.5, 'off', 48)]),
                      ('unison_legato_overlap', dict(glide_s=0.8, unison=1, detune=0, legato=1), [(0.05, 'on', 48, 100), (0.6, 'on', 60, 100), (2.5, 'off', 60), (2.5, 'off', 48)]),
                      ('poly_legato_sep', dict(glide_s=0.8, legato=1), [(0.05, 'on', 48, 100), (0.5, 'off', 48), (0.6, 'on', 60, 100), (2.5, 'off', 60)]),
                      ('poly_legato_overlap_1voice?', dict(glide_s=0.8, legato=1), [(0.05, 'on', 48, 100), (0.6, 'on', 60, 100), (0.61, 'off', 48), (2.5, 'off', 60)])):
    tt, ss = run(cfg, ev, 2.6); m = (tt > 0) & ~np.isnan(ss)
    print(name, 'pitch at t=0.02,0.2,0.4,0.6,1.0:', [round(float(ss[m][np.argmin(np.abs(tt[m] - q))]), 2) for q in (0.02, 0.2, 0.4, 0.6, 1.0)])
# legato envelope behaviour in unison: amp env retrigger?
from scipy.signal import hilbert
for leg in (0, 1):
    h.init(unison=1, detune=0, legato=leg, vca_attack_s=0.6, vca_decay_s=0.6, vca_sustain=0.3)
    a = h.render([(0.05, 'on', 48, 100), (1.5, 'on', 55, 100), (3.0, 'off', 55), (3.0, 'off', 48)], 3.2)
    e = env_rms(a[0], win=0.02); print('unison legato', leg, 'env at 1.45, 1.6, 1.8, 2.2:', [round(float(e[int(t * SR)]), 3) for t in (1.45, 1.6, 1.8, 2.2)])