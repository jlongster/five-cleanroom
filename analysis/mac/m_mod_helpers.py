import numpy as np
SR = 48000
def inst_freq_saw(x, sr=SR):
    d = np.diff(x); thr = 0.4 * d.min()
    idx = np.where(d < thr)[0]
    if len(idx) < 3: return np.array([]), np.array([])
    g = np.r_[True, np.diff(idx) > 3]; starts = idx[g]
    tz = []
    for i in starts:
        lo = max(i - 3, 0); seg = x[lo:i + 6]; mid = 0.5 * (seg.max() + seg.min())
        j = np.where((seg[:-1] >= mid) & (seg[1:] < mid))[0]
        if len(j): j = j[0]; tz.append(lo + j + (seg[j] - mid) / (seg[j] - seg[j + 1]))
    tz = np.array(tz); fr = 1 / np.diff(tz) * sr; tm = (tz[:-1] + tz[1:]) / 2 / sr
    return tm, fr