from five import *
import json
from scipy.optimize import least_squares
h = Host(); R = {}
def nf(n): return 440 * 2 ** ((n - 69) / 12)
# 1. drive: tri (osc B) through filter at max, levels -> THD
rows = []
for lv in (0.1, 0.3, 0.5, 0.7, 1.0):
    for res in (0.0, 0.5, 0.65):
        h.init(sawon1=0, vco_1_level=0, vco_2_level=lv, vco_2_triangle=1, vco_2_saw=1, filter_frequency_hz=0.7, filter_resonance=res)
        a = h.note(36, 100, 0.05, 2.0, 0.05); x = a[0, int(0.5 * SR):int(2.0 * SR)]
        f = f0_precise(x, guess=nf(36)); H = harmonics(x, f, n=30)
        rows.append(dict(level=lv * 10, res=res * 10, h=[round(float(v), 2) for v in db(H) - 20 * np.log10(lv)]))
        print(rows[-1]['level'], rows[-1]['res'], rows[-1]['h'][:14])
R['drive_sawtri'] = rows
# linearity across noise/osc: sum of saw A & B levels at res 0.65
# 3. HPF fit from Lo-freq square step trace
x = np.load('out/osc/hpf_lofreq_square.npy')
d = np.diff(x); i = np.argmax(np.abs(d)); seg = x[i - 5:i + int(0.4 * SR)]
t = (np.arange(len(seg)) - 5) / SR
y = seg[5:]; tt = t[5:]
def m2(p):
    A, f1, f2 = p; w1 = 2 * np.pi * f1; w2 = 2 * np.pi * f2
    # step response of two cascaded 1-pole HPFs
    if abs(w1 - w2) < 1e-6: w2 += 1e-3
    return A * (w1 * np.exp(-w1 * tt) - w2 * np.exp(-w2 * tt)) / (w1 - w2) * 0 + A * (w2 * np.exp(-w2 * tt) * 1 - w1 * np.exp(-w1 * tt)) / (w2 - w1) if False else A * ((w2 * np.exp(-w2 * tt) - w1 * np.exp(-w1 * tt)) / (w2 - w1))
r2 = least_squares(lambda p: m2(p) - y, [y[0], 5, 8], bounds=([-5, 0.1, 0.1], [5, 100, 100]))
r1 = least_squares(lambda p: p[0] * np.exp(-2 * np.pi * p[1] * tt) - y, [y[0], 10])
R['hpf_fit'] = dict(two_pole=dict(A=r2.x[0], f1=r2.x[1], f2=r2.x[2], rms=float(np.sqrt(np.mean(r2.fun ** 2)))), one_pole=dict(A=r1.x[0], f=r1.x[1], rms=float(np.sqrt(np.mean(r1.fun ** 2)))))
print(R['hpf_fit'])
json.dump(R, open('out/misc.json', 'w'), indent=1)