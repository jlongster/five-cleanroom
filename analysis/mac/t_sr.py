from five import *
import sys
h = Host()
N0 = dict(sawon1=0, vco_1_level=0, noise_level=1)
out = {}
for sr in (44100, 48000, 96000):
    for ck in (0.6, 0.8, 1.0):
        h.init(**N0, filter_frequency_hz=ck)
        a = h.render([(0.05, 'on', 60, 100), (6.0, 'off', 60)], 6.1, sr=sr)
        x = a[0, int(0.3 * sr):int(6.0 * sr)]
        f, P = signal.welch(x, sr, nperseg=4096 * sr // 48000)
        out[f'{sr}_{ck}'] = (f, P)
    # unfiltered-ish: osc saw at fixed note for pitch check
    h.init(); a = h.render([(0.05, 'on', 60, 100), (1.0, 'off', 60)], 1.1, sr=sr)
    print(sr, 'C4 f0', f0_precise(a[0, int(0.2 * sr):int(1.0 * sr)], sr=sr, guess=261.6))
np.savez('out/filt/sr_compare.npz', **{k + '_f': v[0] for k, v in out.items()}, **{k + '_P': v[1] for k, v in out.items()})
for ck in (0.6, 0.8, 1.0):
    print('cutoff knob', ck)
    for fq in (100, 1000, 3000, 5000, 8000, 10000, 12000, 15000, 18000, 20000, 21000):
        row = []
        for sr in (44100, 48000, 96000):
            f, P = out[f'{sr}_{ck}']; ref = np.mean(P[(f > 150) & (f < 300)])
            row.append(round(10 * np.log10(np.interp(fq, f, P) / ref), 1))
        print('  ', fq, row)