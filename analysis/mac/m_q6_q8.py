from five import *
import json, sys
from scipy.optimize import least_squares
from m_mod_helpers import inst_freq_saw
h = Host(); R = {}
def nf(n): return 440 * 2 ** ((n - 69) / 12)
N0 = dict(sawon1=0, vco_1_level=0, noise_level=1)
def npsd(dur=10.0, note=60, **kv):
    h.init(**N0); h.set(**kv); a = h.note(note, 100, 0.05, dur, 0.02); x = a[0, int(0.3 * SR):int(dur * SR)]
    return psd(x, nper=4096)
f, Po = npsd(filter_frequency_hz=1.0, filter_key_follow=1, note=108)
def lad(ff, fc, k): s = 1j * ff / fc; return 1 / ((1 + s) ** 4 + k)
grid = [1000, 2000, 3000, 4000, 5000, 6000, 8000, 10000, 12000, 15000]
def sm(P, q):
    m = (f > q * 2 ** (-1 / 24)) & (f < q * 2 ** (1 / 24)); return float(np.mean(P[m]))
# ---- Q6
q6 = {}
for ck in (1.0, 0.95, 0.9):
    for rk in (0.0, 0.3, 0.5, 0.6, 0.65, 0.68):
        _, P = npsd(filter_frequency_hz=ck, filter_resonance=rk)
        r2 = P / Po; m = (f > 40) & (f < 16000)
        nom = 6.9 * 900 ** ck
        out = {}
        # fit 1: fc, k free, gain fixed 0 dB ; fit 2: fc fixed nominal, k free
        r = least_squares(lambda p: 10 * np.log10(np.abs(lad(f[m], p[0], p[1])) ** 2) - 10 * np.log10(r2[m]), [nom, 0.1 + 4 * rk], bounds=([nom / 2, -0.5], [nom * 3, 4.5]))
        r_nom = least_squares(lambda p: 10 * np.log10(np.abs(lad(f[m], nom, p[0])) ** 2) - 10 * np.log10(r2[m]), [0.1 + 4 * rk], bounds=([-0.5], [4.5]))
        i = np.argmax(np.where(m, r2, 0))
        out = dict(nominal=nom, fc_fit=float(r.x[0]), ratio=float(r.x[0] / nom), k_fit=float(r.x[1]), err=float(np.sqrt(np.mean(r.fun ** 2))),
                   k_at_nominal=float(r_nom.x[0]), err_at_nominal=float(np.sqrt(np.mean(r_nom.fun ** 2))),
                   peak_hz=float(f[i]), peak_db=float(10 * np.log10(r2[i])), db=[round(10 * np.log10(sm(P, q) / sm(Po, q)), 2) for q in grid])
        q6[f'{ck}_{rk}'] = out; print('Q6', ck, rk, {k: (round(v, 3) if isinstance(v, float) else v) for k, v in out.items()})
R['q6'] = q6; R['q6_grid'] = grid
# ---- Q7 unison return: envelope (noise source) and pitch (saw)
q7 = {}
for leg in (0, 1):
    for gl in (0.0, 0.8):
        h.init(sawon1=0, vco_1_level=0, noise_level=1.0, unison=1, legato=leg, glide_s=gl, vca_attack_s=0.6, vca_decay_s=0.6, vca_sustain=0.3)
        a = h.render([(0.05, 'on', 48, 100), (2.0, 'on', 60, 100), (4.0, 'off', 60), (6.5, 'off', 48)], 6.7)
        e = env_rms(a[0], win=0.05)
        q7[f'env_leg{leg}_gl{gl}'] = {str(t): round(float(e[int(t * SR)]), 4) for t in (1.9, 3.9, 4.1, 4.3, 4.6, 5.0, 6.0)}
        h.init(unison=1, detune=0.0, legato=leg, glide_s=gl)
        a = h.render([(0.05, 'on', 48, 100), (2.0, 'on', 60, 100), (4.0, 'off', 60), (6.5, 'off', 48)], 6.7)
        tr = {}
        for t in (1.8, 3.8, 4.02, 4.1, 4.2, 4.3, 4.4, 4.6, 4.8, 5.2, 6.0):
            x = a[0, int(t * SR):int((t + 0.04) * SR)]
            X = np.abs(np.fft.rfft(x * np.hanning(len(x)), 32 * len(x))); fr = np.fft.rfftfreq(32 * len(x), 1 / SR)
            mm = (fr > 100) & (fr < 300); tr[str(t)] = round(float(69 + 12 * np.log2(fr[mm][np.argmax(X[mm])] / 440)), 2)
        q7[f'pitch_leg{leg}_gl{gl}'] = tr
        print('Q7', leg, gl, q7[f'env_leg{leg}_gl{gl}'], q7[f'pitch_leg{leg}_gl{gl}'])
# same with poly-mode reference: unison off, return? (poly has no return) skip
R['q7'] = q7
# ---- Q8 Osc B waveforms as PM source -> Osc A pitch, B in Lo-Freq (0.25 Hz-ish) so per-cycle A pitch follows B
q8 = {}
for name, cfg in (('tri', dict(vco_2_triangle=1)), ('saw', dict(vco_2_saw=1)), ('pulse50', dict(vco_2_square=1)),
                  ('pulse25', dict(vco_2_square=1, vco_2_pulse_width=(25.5 - 2) / 98)), ('saw+tri', dict(vco_2_saw=1, vco_2_triangle=1)),
                  ('saw+pulse', dict(vco_2_saw=1, vco_2_square=1)), ('none', dict())):
    rows = {}
    for amt in (0.2, 0.5):
        h.init(freq_1=1, osc_2=amt, vco_2_level=0, vco_2_lfo_mode=1, vco_2_key_follow=0, vco_2_frequency_semitones=0.4, **cfg)
        a = h.note(72, 100, 0.05, 4.0, 0.05); tm, fi = inst_freq_saw(a[0]); st = 12 * np.log2(fi / nf(72)) - 0.058
        m = tm > 0.3
        lo, hi = np.percentile(st[m], 1), np.percentile(st[m], 99)
        rows[str(amt * 10)] = dict(min=round(float(lo), 3), max=round(float(hi), 3), pp=round(float(hi - lo), 3), mean=round(float(st[m].mean()), 3))
    q8[name] = rows; print('Q8', name, rows)
# save one trace for saw to check shape/polarity
h.init(freq_1=1, osc_2=0.5, vco_2_level=0, vco_2_lfo_mode=1, vco_2_key_follow=0, vco_2_frequency_semitones=0.4, vco_2_saw=1)
a = h.note(72, 100, 0.05, 4.0, 0.05); tm, fi = inst_freq_saw(a[0]); q8['saw_trace'] = dict(t=tm[::5].tolist(), semis=(12 * np.log2(fi / nf(72)))[::5].tolist())
R['q8'] = q8
json.dump(R, open('out/q6_q8.json', 'w'), indent=1)