"""Oscillator measurements part 2."""
from five import *
import json, os
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
h = Host(); R = {}
def nf(n, tune=440.0): return tune * 2 ** ((n - 69) / 12)
def cents(f, ref): return 1200 * np.log2(f / ref)
def seg(a, t0, t1, ch=0): return a[ch, int(t0 * SR):int(t1 * SR)]
def fold(x, f0, sr=SR, bins=512):
    ph = (np.arange(len(x)) * f0 / sr) % 1.0
    idx = (ph * bins).astype(int)
    s = np.bincount(idx, weights=x, minlength=bins); c = np.bincount(idx, minlength=bins)
    return s / np.maximum(c, 1)

# high notes tracking
rows = []
for n in range(96, 128, 2):
    h.init(); a = h.note(n, 100, 0.05, 1.0, 0.05)
    x = seg(a, 0.2, 1.0)
    X = np.abs(np.fft.rfft(x * np.hanning(len(x)))); f = np.fft.rfftfreq(len(x), 1 / SR)
    fpk = f[np.argmax(X)]
    fp = f0_precise(x, guess=fpk)
    rows.append(dict(note=n, nominal=nf(n), f0=fp, cents=cents(fp, nf(n)), rms=rms(x)))
    print('hi', n, round(nf(n), 1), round(fp, 2), round(cents(fp, nf(n)), 2), round(rms(x), 4))
R['keytrack_high'] = rows

# Phase at note on: is the oscillator reset at note-on? (render the same note 6x, compare first ms)
starts = []
for i in range(6):
    h.init(); a = h.render([(0.05, 'on', 48, 100), (0.5, 'off', 48)], 0.6)
    starts.append(a[0, int(0.05 * SR) - 10:int(0.05 * SR) + 400])
starts = np.array(starts)
R['phase_reset'] = dict(max_pairwise_diff=float(np.abs(starts - starts[0]).max()))
# without settle/kill: consecutive notes in the same render
a = h.render([(0.05, 'on', 48, 100), (0.30, 'off', 48), (0.5, 'on', 48, 100), (0.75, 'off', 48), (1.0, 'on', 48, 100), (1.25, 'off', 48)], 1.4)
s3 = [a[0, int(t * SR):int(t * SR) + 400] for t in (0.05, 0.5, 1.0)]
R['phase_reset']['consecutive_diff'] = [float(np.abs(s3[i] - s3[0]).max()) for i in range(3)]
print('phase', R['phase_reset'])
fig, ax = plt.subplots(figsize=(10, 4))
for i, s in enumerate(s3): ax.plot(np.arange(len(s)) / SR * 1000, s, label=f'note-on #{i+1}')
ax.set_xlabel('ms after note-on'); ax.legend(); ax.set_title('Osc A saw, note 48: first 8 ms of three consecutive notes')
plt.savefig('out/plots/osc_phase_at_noteon.png', dpi=90); plt.close()

# Waveform combination analysis at note 36 (same render can't isolate, so align by fold + circular xcorr)
def folded(cfg, n=36):
    h.init(**cfg); a = h.note(n, 100, 0.05, 1.5, 0.05); x = seg(a, 0.3, 1.5)
    f = f0_precise(x, guess=nf(n)); return fold(x, f, bins=1024), f
def align_to_edge(w):
    d = np.diff(np.r_[w, w[0]]); i = np.argmin(d); return np.roll(w, -i - 1)
combos = {}
Bb = dict(sawon1=0, vco_1_level=0, vco_2_level=1)
for n in (36, 60):
    saw, _ = folded(dict(Bb, vco_2_saw=1), n); tri, _ = folded(dict(Bb, vco_2_triangle=1), n); pul, _ = folded(dict(Bb, vco_2_square=1), n)
    st, _ = folded(dict(Bb, vco_2_saw=1, vco_2_triangle=1), n); sp, _ = folded(dict(Bb, vco_2_saw=1, vco_2_square=1), n)
    tp, _ = folded(dict(Bb, vco_2_triangle=1, vco_2_square=1), n); stp, _ = folded(dict(Bb, vco_2_saw=1, vco_2_triangle=1, vco_2_square=1), n)
    combos[n] = dict(saw=saw, tri=tri, pulse=pul, saw_tri=st, saw_pulse=sp, tri_pulse=tp, saw_tri_pulse=stp)
json.dump({str(k): {kk: vv.tolist() for kk, vv in v.items()} for k, v in combos.items()}, open('out/osc/combos_raw.json', 'w'))

# Level knob curves
rows = []
for x in np.linspace(0, 1, 21):
    h.init(vco_1_level=x); a = h.note(48, 100, 0.05, 0.8, 0.05)
    rows.append(dict(knob=float(x), display=h.get('vco_1_level'), rms=rms(seg(a, 0.3, 0.8))))
R['levelA'] = rows; print('levelA', [(r['display'], round(r['rms'], 4)) for r in rows])
rows = []
for x in np.linspace(0, 1, 21):
    h.init(sawon1=0, vco_1_level=0, vco_2_level=x, vco_2_triangle=1); a = h.note(48, 100, 0.05, 0.8, 0.05)
    xx = seg(a, 0.3, 0.8); f = f0_precise(xx, guess=nf(48)) if rms(xx) > 1e-5 else nf(48); H = harmonics(xx, f, n=7)
    rows.append(dict(knob=float(x), display=h.get('vco_2_level'), rms=rms(xx), h1=float(np.abs(H[0])), h2_db_rel=float(db(H[1]) - db(H[0])), h3_db_rel=float(db(H[2]) - db(H[0]))))
R['levelB_tri'] = rows; print('levelB', [(r['display'], round(r['rms'], 4), round(r['h2_db_rel'], 1)) for r in rows])

# Sync
rows = []; sw = {}
for st in (0, 3, 7, 12, 17, 24, 31, 36):
    h.init(vco_1_sync=1, vco_1_frequency_semitones=(st + 24) / 60, vco_2_level=0, vco_2_saw=1)
    a = h.note(48, 100, 0.05, 1.0, 0.05); x = seg(a, 0.3, 1.0)
    f = f0_precise(x, guess=nf(48)); H = harmonics(x, f, n=40)
    rows.append(dict(semis=st, f0=f, f0_cents_vs_B=cents(f, nf(48)), rms=rms(x), harm_db=[round(float(v), 2) for v in db(H)]))
    sw[st] = fold(x, f, bins=1024).tolist()
    print('sync', st, round(f, 3), round(rms(x), 4))
R['sync'] = rows; json.dump(sw, open('out/osc/sync_waves.json', 'w'))
# sync with B silent but saw selected vs no wave selected on B
h.init(vco_1_sync=1, vco_1_frequency_semitones=(7 + 24) / 60, vco_2_level=0)
a = h.note(48, 100, 0.05, 1.0, 0.05); x = seg(a, 0.3, 1.0); R['sync_no_B_wave'] = dict(f0=f0_precise(x, guess=nf(48)), rms=rms(x))
print('sync no B wave', R['sync_no_B_wave'])
fig, axs = plt.subplots(2, 4, figsize=(16, 6))
for ax, (k, w) in zip(axs.flat, sw.items()):
    ax.plot(np.linspace(0, 1, 1024, endpoint=False), w); ax.set_title(f'Osc A synced, A = B + {k} st'); ax.grid(alpha=.3)
plt.tight_layout(); plt.savefig('out/plots/osc_sync_waveforms.png', dpi=80); plt.close()

json.dump(R, open('out/osc/osc2.json', 'w'), indent=1, default=float)