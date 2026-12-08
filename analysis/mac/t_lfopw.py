from five import *
h = Host()
def nf(n): return 440 * 2 ** ((n - 69) / 12)
for mw in (0.0, 0.05, 0.1, 0.3, 1.0):
    h.init(sawon1=0, vco_1_square=1, mw_lfo_vco_1_pulse_width_modulation=1, mod_wheel=mw, lfo_rate_unsynced_hz=0.3)
    a = h.note(48, 100, 0.05, 5.0, 0.05); x = a[0]
    # duty from sign relative to running median over windows of 4 periods using fold
    out = []
    W = int(0.05 * SR)
    for s in range(int(0.3 * SR), int(5.0 * SR) - W, W):
        seg = x[s:s + W]; f = nf(48) * 2 ** (1.29 / 1200)
        ph = (np.arange(s, s + W) * f / SR) % 1; idx = (ph * 256).astype(int)
        w = np.bincount(idx, weights=seg, minlength=256) / np.maximum(np.bincount(idx, minlength=256), 1)
        out.append(np.mean(w > 0.5 * (w.max() + w.min())) if w.max() - w.min() > 0.05 else np.nan)
    out = np.array(out); print(mw, 'duty min/max', np.nanmin(out).round(3), np.nanmax(out).round(3), 'silent frac', np.mean(np.isnan(out)).round(3))