from five import *
import json, csv
h = Host()
N0 = dict(sawon1=0, vco_1_level=0, noise_level=1)
DUR = 14.0
def npsd(note=60, **kv):
    h.init(**N0); h.set(**kv); a = h.note(note, 100, 0.05, DUR, 0.02); x = a[0, int(0.3 * SR):int(DUR * SR)]
    return psd(x, nper=4096)
f, Po = npsd(filter_frequency_hz=1.0, filter_key_follow=1, note=108)
def band(P, q, hw):
    m = (f >= q - hw) & (f < q + hw); return float(10 * np.log10(np.mean(P[m]) / np.mean(Po[m])))
runs = {}
for ck in (1.0, 0.95):
    for rk in (0.5, 0.6, 0.68):
        runs[f'knob{ck}_res{rk*10:.1f}'] = npsd(filter_frequency_hz=ck, filter_resonance=rk)[1]
grid6 = [1000, 2000, 3000, 4000, 5000, 6000, 8000, 10000, 12000, 15000]
rows2 = []
for ck in (0.85, 0.8):
    for rk in (0.0, 0.3, 0.5, 0.6, 0.65, 0.68):
        P = npsd(filter_frequency_hz=ck, filter_resonance=rk)[1]; runs[f'knob{ck}_res{rk*10:.1f}'] = P
# Q9.3: same nominal via key follow (+2 oct at note 60) and via env amount
k_kf = np.log(6210 / 4 / 6.9) / np.log(900)
for rk in (0.0, 0.5, 0.65):
    runs[f'knob1.0_res{rk*10:.1f}_ref'] = runs.get(f'knob1.0_res{rk*10:.1f}') if rk == 0.5 else npsd(filter_frequency_hz=1.0, filter_resonance=rk)[1]
    runs[f'kf_res{rk*10:.1f}'] = npsd(filter_frequency_hz=k_kf, filter_key_follow=1, filter_resonance=rk, note=60)[1]
    runs[f'knob0.8_kf_res{rk*10:.1f}'] = npsd(filter_frequency_hz=0.8, filter_key_follow=1, filter_resonance=rk, note=60)[1]
    # env: 2 octaves via env amount at sustain 1: amount = 2/1.1135/10
    runs[f'env_res{rk*10:.1f}'] = npsd(filter_frequency_hz=k_kf, filter_envelope_modulation=2 / 1.1135 / 10, vcf_sustain=1.0, filter_resonance=rk)[1]
print('k_kf', k_kf, 'display', h.disp('filter_frequency_hz', k_kf))
# self-osc check of the routes (nominal equality)
so = {}
for nm, kv in (('knob1.0', dict(filter_frequency_hz=1.0)), ('kf', dict(filter_frequency_hz=k_kf, filter_key_follow=1)), ('env', dict(filter_frequency_hz=k_kf, filter_envelope_modulation=2 / 1.1135 / 10, vcf_sustain=1.0)),
               ('knob0.8_kf', dict(filter_frequency_hz=0.8, filter_key_follow=1))):
    h.init(sawon1=0, vco_1_level=0, filter_resonance=1.0, **kv); a = h.note(60, 100, 0.05, 2.0, 0.05); so[nm] = f0_precise(a[0, int(1.0 * SR):int(2.0 * SR)])
print('selfosc', so)
# outputs
with open('spec_data/filter_hicut_fullres.csv', 'w', newline='') as fh:
    w = csv.writer(fh); keys = list(runs); w.writerow(['hz'] + keys)
    for i in np.where((f >= 500) & (f <= 16000))[0]:
        w.writerow([round(float(f[i]), 2)] + [round(float(10 * np.log10(runs[k][i] / Po[i])), 2) for k in keys])
g250 = list(range(3000, 9001, 250))
T1 = {k: [round(band(runs[k], q, 125), 2) for q in g250] for k in runs if k.startswith(('knob1.0_res', 'knob0.95')) and not k.endswith('_ref')}
T2 = {k: [round(band(runs[k], q, 2 ** (1 / 24) * q - q), 2) for q in grid6] for k in runs if k.startswith(('knob0.85', 'knob0.8_res'))}
T3 = {k: [round(band(runs[k], q, 125), 2) for q in g250] for k in runs if k.startswith(('kf_', 'env_', 'knob1.0_res0.0', 'knob1.0_res5.0', 'knob1.0_res6.5', 'knob0.8_kf'))}
# peak & -3 dB width from full res (smoothed over 3 bins)
def peakinfo(P):
    r = np.convolve(10 * np.log10(P / Po), np.ones(5) / 5, mode='same'); m = (f > 1000) & (f < 12000); i = np.argmax(np.where(m, r, -999))
    pk = r[i]; lo = i
    while lo > 0 and r[lo] > pk - 3: lo -= 1
    hi = i
    while hi < len(r) - 1 and r[hi] > pk - 3: hi += 1
    return dict(peak_hz=round(float(f[i]), 1), peak_db=round(float(pk), 2), lo3_hz=round(float(f[lo]), 1), hi3_hz=round(float(f[hi]), 1))
PK = {k: peakinfo(v) for k, v in runs.items() if '_res0.0' not in k}
json.dump(dict(g250=g250, grid6=grid6, T1=T1, T2=T2, T3=T3, peaks=PK, selfosc=so, k_kf=k_kf), open('out/q9.json', 'w'), indent=1)
for k, v in T1.items(): print(k, v)
for k, v in T2.items(): print(k, v)
for k, v in T3.items(): print(k, v)
for k, v in PK.items(): print(k, v)