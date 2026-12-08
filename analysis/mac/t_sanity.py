from five import *
import time
h=Host()
h.init()
for k in ['vco_1_frequency_semitones','filter_frequency_hz','master_volume_db','vca_sustain','vca_attack_s','vca_release_s','pitch_bend_range_semitones','fx1_bypass']:
    print(k, h.get(k))
t=time.time()
a=h.note(60, 100, 0.05, 1.0, 0.3)
print('render time', time.time()-t, a.shape)
x=mono(a)
print('pre-note max', np.abs(a[:, :int(0.04*SR)]).max())
print('peak', np.abs(a).max(), 'L-R diff', np.abs(a[0]-a[1]).max())
seg=a[0, int(0.3*SR):int(1.0*SR)]
f=f0_precise(seg)
print('f0', f, 'DC', seg.mean(), 'rms', rms(seg))
H=harmonics(seg, f, n=12)
print('harm dB rel1', np.round(db(H)-db(H[0]),2))
print('harm phases', np.round(np.angle(H/H[0]**np.arange(1,13)),2))
b=h.note(60,100,0.05,1.0,0.3)
print('repeat diff', np.abs(a-b).max())