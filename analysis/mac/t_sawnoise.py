from five import *
import json
from scipy.optimize import least_squares
h = Host()
def nf(n): return 440 * 2 ** ((n - 69) / 12)
out = {}
for ck in (0.8, 1.0):
    h.init(filter_frequency_hz=ck); a = h.note(36, 100, 0.05, 4.0, 0.05); x = a[0, int(0.5 * SR):int(4.0 * SR)]
    f0 = f0_precise(x, guess=nf(36)); H = harmonics(x, f0, n=360)
    k = np.arange(1, 361); fr = k * f0; m = fr < 23000
    rel = db(H[m]) - db(1 / k[m]); rel -= np.mean(rel[(fr[m] > 150) & (fr[m] < 300)])
    d = np.load('out/filt/sr_compare.npz'); fN = d[f'48000_{ck}_f']; PN = d[f'48000_{ck}_P']; refN = np.mean(PN[(fN > 150) & (fN < 300)])
    nz = 10 * np.log10(np.interp(fr[m], fN, PN) / refN)
    print('cutoff', ck)
    for q in (1000, 3000, 5000, 8000, 10000, 12000, 15000, 18000, 20000, 22000):
        i = np.argmin(np.abs(fr[m] - q)); print('  %6.0f saw %.1f noise %.1f' % (fr[m][i], rel[i], nz[i]))
    out[str(ck)] = dict(f=fr[m].tolist(), saw_rel_db=rel.tolist(), noise_rel_db=nz.tolist())
json.dump(out, open('out/filt/saw_vs_noise.json', 'w'))
# max cutoff ceiling via key follow (noise PSD) at very high notes
for n in (60, 84, 96, 108, 120):
    h.init(sawon1=0, vco_1_level=0, noise_level=1, filter_frequency_hz=1.0, filter_key_follow=1)
    a = h.note(n, 100, 0.05, 4.0, 0.05); x = a[0, int(0.3 * SR):int(4 * SR)]; f, P = psd(x, nper=4096)
    ref = np.mean(P[(f > 150) & (f < 300)])
    print('kf note', n, [round(10 * np.log10(np.interp(q, f, P) / ref), 1) for q in (1000, 5000, 10000, 15000, 20000, 22000)])