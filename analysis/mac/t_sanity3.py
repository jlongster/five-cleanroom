from five import *
h=Host()
def cent(a):
    x=a[0,int(0.3*SR):int(1.0*SR)]; X=np.abs(np.fft.rfft(x*np.hanning(len(x))))**2; f=np.fft.rfftfreq(len(x),1/SR)
    return round(float((f*X).sum()/X.sum()),1), round(rms(x),4), round(float(np.abs(a[0]-a[1]).max()),4)
h.init(); print('init', cent(h.note()))
h.init(filter_frequency_hz=0.5); print('cut0.5', cent(h.note()))
h.init(fx1_bypass=0,fx2_bypass=0,fx3_bypass=0); print('fx unbypass', cent(h.note()))
h.init(); h.set(**{k:v for k,v in h.factory.items() if k.startswith('fx')}); print('fx factory', cent(h.note()))
h.init(modulations_section_on_off=0); print('modsec0', cent(h.note()))
h.init(keyboard_section_on_off=0); print('kbsec0', cent(h.note()))
h.init(brightness=1); print('bright1', cent(h.note()), h.get('filter_frequency_hz'))
h.init(time=0); print('time0', cent(h.note()))
h.init(vco_1_level=0); print('vco1 off', cent(h.note()))