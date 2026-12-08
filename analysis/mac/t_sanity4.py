from five import *
import sys
h=Host()
def cent(a):
    x=a[0,int(0.3*SR):int(1.0*SR)]; X=np.abs(np.fft.rfft(x*np.hanning(len(x))))**2; f=np.fft.rfftfreq(len(x),1/SR)
    return round(float((f*X).sum()/X.sum()),1), round(rms(x),4)
msgs=[Message('note_on',note=60,velocity=100,time=0.05), Message('note_off',note=60,time=1.05)]
def r(reset):
    return np.asarray(h.p.process(msgs, duration=1.3, sample_rate=SR, num_channels=2, buffer_size=256, reset=reset))
h.init(); print('A reset=F', cent(r(False)))
h.init(vco_1_level=0); print('B vco off reset=F', cent(r(False)))
print('B2 again', cent(r(False)))
h.init(vco_1_level=0); print('C vco off reset=T', cent(r(True)))
# try setattr API
h.p.vco_1_level = 0.0
print('D setattr', cent(r(False)), h.get('vco_1_level'))