import numpy as np, csv
from scipy.optimize import least_squares
rows = list(csv.reader(open('spec_data/filter_hicut_fullres.csv'))); hdr = rows[0]; D = np.array([[float(v) for v in r] for r in rows[1:]])
f = D[:, 0]
def lad(ff, fc, k): s = 1j * ff / fc; return 1 / ((1 + s) ** 4 + k)
for col, ck in (('knob0.8_res0.0', 0.8), ('knob0.85_res0.0', 0.85)):
    y = D[:, hdr.index(col)]; nom = 6.9 * 900 ** ck; m = (f < 16000) & (y > -80)
    r = least_squares(lambda p: 20 * np.log10(np.abs(lad(f[m], p[0], p[1]))) - y[m], [nom, 0.0], bounds=([nom / 2, -0.5], [nom * 3, 2]))
    rn = least_squares(lambda p: 20 * np.log10(np.abs(lad(f[m], nom, p[0]))) - y[m], [0.0], bounds=([-0.5], [2]))
    print(col, 'nominal', round(nom, 1), 'fc_fit', round(r.x[0], 1), 'ratio', round(r.x[0] / nom, 3), 'k', round(r.x[1], 3), 'rms', round(np.sqrt(np.mean(r.fun ** 2)), 2), '| at nominal k', round(rn.x[0], 3), 'rms', round(np.sqrt(np.mean(rn.fun ** 2)), 2))