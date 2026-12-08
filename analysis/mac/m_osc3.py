"""Oscillator part 3: combo vs PW, Lo-Freq mode, key follow off, output HPF, aliasing, drift/dispersion."""
from five import *
import json
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
h = Host(); R = {}
def nf(n, tune=440.0): return tune * 2 ** ((n - 69) / 12)
def cents(f, ref): return 1200 * np.log2(f / ref)
def seg(a, t0, t1, ch=0): return a[ch, int(t0 * SR):int(t1 * SR)]
def fold(x, f0, sr=SR, bins=1024):
    ph = (np.arange(len(x)) * f0 / sr) % 1.0; idx = (ph * bins).astype(int)
    return np.bincount(idx, weights=x, minlength=bins) / np.maximum(np.bincount(idx, minlength=bins), 1)
def edge(w): return int(np.argmin(np.diff(np.r_[w, w[0]])))
Bb = dict(sawon1=0, vco_1_level=0, vco_2_level=1)
def fw(cfg, n=48):
    h.init(**cfg); a = h.note(n, 100, 0.05, 1.2, 0.05); x = seg(a, 0.3, 1.2); f = f0_precise(x, guess=nf(n)); return fold(x, f)

# combo weights vs pulse width
rows = []
for pwk in (0.1, 0.25, 0.5, 0.75, 0.9):
    saw = fw(dict(Bb, vco_2_saw=1)); saw = np.roll(saw, -edge(saw))
    pul = fw(dict(Bb, vco_2_square=1, vco_2_pulse_width=pwk))
    sp = fw(dict(Bb, vco_2_saw=1, vco_2_square=1, vco_2_pulse_width=pwk)); sp = np.roll(sp, -edge(sp))
    best = None; N = len(saw)
    for s in range(N):
        p1 = np.roll(pul, -s); A = np.c_[saw, p1, np.ones(N)]; k, *_ = np.linalg.lstsq(A, sp, rcond=None)
        r = np.sqrt(np.mean((A @ k - sp) ** 2))
        if best is None or r < best[0]: best = (r, s, k)
    rows.append(dict(pw_knob=pwk, pw_display=h.get('vco_2_pulse_width'), w_saw=float(best[2][0]), w_pulse=float(best[2][1]), err=float(best[0])))
    print('combo pw', rows[-1])
R['saw_pulse_vs_pw'] = rows

# Lo-Freq mode: osc B frequency vs knob, keyboard on/off
rows = []
for st in (-24, -12, 0, 12, 24, 36):
    for kf in (1, 0):
        for n in (48, 72):
            h.init(**Bb, vco_2_saw=1, vco_2_lfo_mode=1, vco_2_key_follow=kf, vco_2_frequency_semitones=(st + 24) / 60, vca_release_s=0)
            T = 12.0
            a = h.note(n, 100, 0.05, T, 0.05); x = seg(a, 0.5, T)
            # count falling edges of saw
            d = np.diff(x); thr = d.min() * 0.5
            idx = np.where(d < thr)[0]; idx = idx[np.r_[True, np.diff(idx) > 10]]
            f = (len(idx) - 1) / ((idx[-1] - idx[0]) / SR) if len(idx) > 2 else None
            if f is None:
                f = f0_precise(x, guess=None) if rms(x) > 1e-4 else None
            rows.append(dict(semis=st, key_follow=kf, note=n, f=f, n_edges=len(idx)))
            print('lofreq', rows[-1])
R['lofreq'] = rows

# Key follow off (audio range)
rows = []
for st in (-24, 0, 36):
    for n in (36, 60, 84):
        h.init(**Bb, vco_2_saw=1, vco_2_key_follow=0, vco_2_frequency_semitones=(st + 24) / 60)
        a = h.note(n, 100, 0.05, 1.5, 0.05); x = seg(a, 0.3, 1.5)
        X = np.abs(np.fft.rfft(x * np.hanning(len(x)))); fr = np.fft.rfftfreq(len(x), 1 / SR)
        f = f0_precise(x, guess=fr[np.argmax(X[5:]) + 5])
        rows.append(dict(semis=st, note=n, f=f)); print('kfoff', rows[-1])
R['keyfollow_off'] = rows

# output high-pass: square in Lo-Freq mode at slowest, note-on during a flat part
h.init(**Bb, vco_2_square=1, vco_2_lfo_mode=1, vco_2_key_follow=0, vco_2_frequency_semitones=0.0)
a = h.render([(0.05, 'on', 60, 100), (6.0, 'off', 60)], 6.2)
np.save('out/osc/hpf_lofreq_square.npy', a[0])
x = a[0]
R['hpf_square_trace'] = dict(t=list(np.round(np.arange(0, 6.2, 0.01), 3)), y=[float(v) for v in x[::480]])
fig, ax = plt.subplots(figsize=(10, 4)); ax.plot(np.arange(len(x)) / SR, x); ax.set_title('Osc B square, Lo-Freq mode, slowest, keyboard off'); ax.set_xlabel('s')
plt.savefig('out/plots/osc_lofreq_square.png', dpi=80); plt.close()

# Low-frequency response via saw harmonics at very low note (8.18 Hz for note 0)
rows = []
for n in (0, 12, 24):
    h.init(); a = h.note(n, 100, 0.05, 6.0, 0.05); x = seg(a, 1.0, 6.0); f = f0_precise(x, guess=nf(n)); H = harmonics(x, f, n=30)
    k = np.arange(1, 31); ideal = db(1 / k)
    rows.append(dict(note=n, f0=f, rel_db=[round(float(v), 2) for v in (db(H) - ideal) - (db(H) - ideal)[-1]]))
    print('lowresp', n, rows[-1]['rel_db'][:10])
R['low_harm'] = rows

# Aliasing: inharmonic energy at high notes
rows = []
for n in (84, 96, 102, 108):
    for cfg_name, cfg in (('saw', {}), ('pulse', dict(sawon1=0, vco_1_square=1))):
        h.init(**cfg); a = h.note(n, 100, 0.05, 1.0, 0.05); x = seg(a, 0.2, 1.0)
        f = f0_precise(x, guess=nf(n)); N = len(x); X = np.abs(np.fft.rfft(x * np.blackman(N))) ** 2; fr = np.fft.rfftfreq(N, 1 / SR)
        harm = np.zeros_like(X, bool)
        for k in range(1, int(24000 / f) + 1): harm |= np.abs(fr - k * f) < 8
        harm |= fr < 15
        rows.append(dict(note=n, wave=cfg_name, f0=f, inharmonic_db=float(10 * np.log10(X[~harm].sum() / X[harm].sum()))))
        print('alias', rows[-1])
R['aliasing'] = rows
json.dump(R, open('out/osc/osc3.json', 'w'), indent=1, default=float)