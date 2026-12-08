"""Oscillator measurements."""
from five import *
import json, sys, os
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
os.makedirs('out/osc', exist_ok=True); os.makedirs('out/plots', exist_ok=True)
h = Host(); R = {}
def nf(n, tune=440.0): return tune * 2 ** ((n - 69) / 12)
def cents(f, ref): return 1200 * np.log2(f / ref)

def fold(x, f0, sr=SR, bins=512):
    ph = (np.arange(len(x)) * f0 / sr) % 1.0
    idx = (ph * bins).astype(int)
    s = np.bincount(idx, weights=x, minlength=bins); c = np.bincount(idx, minlength=bins)
    return s / np.maximum(c, 1)

def seg(a, t0, t1, ch=0): return a[ch, int(t0 * SR):int(t1 * SR)]

def wave_info(a, t0, t1, guess):
    x = seg(a, t0, t1)
    f = f0_precise(x, guess=guess)
    w = fold(x, f)
    # rotate so the largest negative step (saw reset / pulse falling edge) is at 0
    H = harmonics(x, f, n=60)
    return dict(f0=f, rms=rms(x), peak=float(np.abs(x).max()), dc=float(x.mean()),
                harm_db=[round(float(v), 2) for v in db(H)], harm_ph=[round(float(v), 3) for v in np.angle(H)]), w

# ---- 1. Waveforms ----
configs = {
 'A_saw': dict(sawon1=1),
 'A_pulse50': dict(sawon1=0, vco_1_square=1),
 'A_saw+pulse50': dict(sawon1=1, vco_1_square=1),
 'B_saw': dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1),
 'B_tri': dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_triangle=1),
 'B_pulse50': dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_square=1),
 'B_saw+tri': dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1, vco_2_triangle=1),
 'B_saw+tri+pulse': dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1, vco_2_triangle=1, vco_2_square=1),
 'A_none_level10': dict(sawon1=0),
}
R['waves'] = {}
waves = {}
for name, cfg in configs.items():
    for n in (36, 60, 84):
        h.init(**cfg); a = h.note(n, 100, 0.05, 1.0, 0.2)
        if np.abs(a).max() < 1e-6:
            R['waves'][f'{name}@{n}'] = dict(silent=True); continue
        info, w = wave_info(a, 0.4, 1.0, nf(n))
        info['LR_equal'] = bool(np.abs(a[0] - a[1]).max() < 1e-7)
        R['waves'][f'{name}@{n}'] = info; waves[f'{name}@{n}'] = w.tolist()
        print(name, n, round(info['f0'], 3), round(info['rms'], 4), round(info['peak'], 4), round(info['dc'], 5), info['harm_db'][:6])
json.dump(waves, open('out/osc/folded_waves.json', 'w'))

fig, axs = plt.subplots(3, 3, figsize=(14, 9))
for ax, name in zip(axs.flat, configs):
    for n in (36, 60):
        k = f'{name}@{n}'
        if k in waves: ax.plot(np.linspace(0, 1, 512, endpoint=False), waves[k], label=f'note {n}')
    ax.set_title(name); ax.grid(alpha=.3); ax.legend(fontsize=7)
plt.tight_layout(); plt.savefig('out/plots/osc_waveforms.png', dpi=90); plt.close()

# ---- 2. Pulse width sweep (osc A and B) ----
R['pw'] = {}
for osc in ('A', 'B'):
    rows = []
    for x in np.linspace(0, 1, 21):
        if osc == 'A': cfg = dict(sawon1=0, vco_1_square=1, vco_1_pulse_width=x)
        else: cfg = dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_square=1, vco_2_pulse_width=x)
        h.init(**cfg); a = h.note(48, 100, 0.05, 1.0, 0.1)
        x0 = seg(a, 0.4, 1.0)
        disp = h.get('vco_1_pulse_width' if osc == 'A' else 'vco_2_pulse_width')
        if np.abs(x0).max() < 1e-5:
            rows.append(dict(knob=float(x), display=disp, rms=0, duty=None)); continue
        f = f0_precise(x0, guess=nf(48)); w = fold(x0, f, bins=2048)
        thr = 0.5 * (w.max() + w.min()); duty = float((w > thr).mean())
        H = harmonics(x0, f, n=8)
        rows.append(dict(knob=float(x), display=disp, rms=rms(x0), peak=float(np.abs(x0).max()), dc=float(x0.mean()), duty=duty,
                         hi=float(w.max()), lo=float(w.min()), h1_db=float(db(H[0])), h2_db=float(db(H[1]))))
        print(osc, rows[-1])
    R['pw'][osc] = rows

# ---- 3. Key tracking / tuning ----
rows = []
for n in list(range(12, 121, 6)):
    for rep in range(2):
        h.init(); a = h.note(n, 100, 0.05, 1.5 if n > 30 else 3.0, 0.1)
        x = seg(a, 0.3, 1.5 if n > 30 else 3.0)
        f = f0_precise(x, guess=nf(n))
        rows.append(dict(note=n, rep=rep, f0=f, cents=cents(f, nf(n))))
    print('key', n, [round(r['cents'], 2) for r in rows[-2:]])
R['keytrack_A'] = rows
rows = []
for n in (24, 48, 60, 72, 96):
    h.init(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1); a = h.note(n, 100, 0.05, 1.5, 0.1)
    f = f0_precise(seg(a, 0.3, 1.5), guess=nf(n)); rows.append(dict(note=n, f0=f, cents=cents(f, nf(n))))
R['keytrack_B'] = rows; print('keyB', rows)

# ---- 4. Frequency knobs ----
rows = []
for st in range(-24, 37):
    x = (st + 24) / 60
    h.init(vco_1_frequency_semitones=x); a = h.note(48, 100, 0.05, 1.0, 0.1)
    f = f0_precise(seg(a, 0.3, 1.0), guess=nf(48 + st))
    rows.append(dict(knob=x, display=h.get('vco_1_frequency_semitones'), f0=f, semis=12 * np.log2(f / nf(48))))
R['freqA'] = rows; print('freqA', [round(r['semis'], 3) for r in rows])
rows = []
for st in range(-24, 37, 3):
    x = (st + 24) / 60
    h.init(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1, vco_2_frequency_semitones=x); a = h.note(48, 100, 0.05, 1.0, 0.1)
    f = f0_precise(seg(a, 0.3, 1.0), guess=nf(48 + st))
    rows.append(dict(knob=x, display=h.get('vco_2_frequency_semitones'), f0=f, semis=12 * np.log2(f / nf(48))))
R['freqB'] = rows; print('freqB', [round(r['semis'], 3) for r in rows])
rows = []
for x in np.linspace(0, 1, 21):
    h.init(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1, vco_2_fine_tune_cents=x); a = h.note(60, 100, 0.05, 1.5, 0.1)
    f = f0_precise(seg(a, 0.3, 1.5), guess=nf(60))
    rows.append(dict(knob=float(x), display=h.get('vco_2_fine_tune_cents'), f0=f, cents=cents(f, nf(60))))
R['fineB'] = rows; print('fineB', [(r['display'], round(r['cents'], 2)) for r in rows])
rows = []
for x in np.linspace(0, 1, 9):
    h.init(master_tune_hz=x); a = h.note(69, 100, 0.05, 1.0, 0.1)
    f = f0_precise(seg(a, 0.3, 1.0), guess=440)
    rows.append(dict(knob=float(x), display=h.get('master_tune_hz'), f0=f))
R['master_tune'] = rows; print('mtune', [(r['display'], round(r['f0'], 2)) for r in rows])

json.dump(R, open('out/osc/osc1.json', 'w'), indent=1, default=float)