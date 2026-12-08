from five import *
h = Host()
N0 = dict(sawon1=0, vco_1_level=0, noise_level=1)
# fully-open reference (noise), long
h.init(**N0, filter_frequency_hz=1.0, filter_key_follow=1); a = h.note(108, 100, 0.05, 12.0, 0.05)
x = a[0, int(0.3 * SR):int(12 * SR)]; f, P = psd(x, nper=4096)
np.savez('out/filt/open_ref.npz', f=f, P=P)
# high nominal cutoffs via key follow at note 48 (factor 2)
rows = {}
for nom in (6000, 8000, 10000, 12000, 14000, 16000, 20000, 24000):
    k = np.log(nom / 2 / 6.9) / np.log(900)
    h.init(**N0, filter_frequency_hz=k, filter_key_follow=1); a = h.note(48, 100, 0.05, 6.0, 0.05)
    x = a[0, int(0.3 * SR):int(6 * SR)]; f, Pk = psd(x, nper=4096); rows[str(nom)] = Pk
np.savez('out/filt/high_cut.npz', f=f, **rows)
# saw fully open: osc B key-follow off (fixed ~92 Hz), filter kf on, note 108
h.init(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1, vco_2_key_follow=0, filter_frequency_hz=1.0, filter_key_follow=1)
a = h.note(108, 100, 0.05, 4.0, 0.05); x = a[0, int(0.5 * SR):int(4 * SR)]
f0 = f0_precise(x, guess=92.17); H = harmonics(x, f0, n=255); kk = np.arange(1, 256)
np.savez('out/filt/saw_open.npz', f0=f0, H=H)
rel = db(H) - db(1 / kk); fr = kk * f0
ref = np.mean(rel[(fr > 150) & (fr < 300)])
for q in (500, 1000, 3000, 5000, 8000, 10000, 12000, 15000, 18000, 20000, 22000):
    i = np.argmin(np.abs(fr - q)); print('saw open %6.0f %.2f' % (fr[i], rel[i] - ref), ' noise open %.2f' % (10 * np.log10(np.interp(q, f, P) / np.mean(P[(f > 150) & (f < 300)]))))