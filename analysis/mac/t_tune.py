from five import *
h=Host()
def nf(n): return 440*2**((n-69)/12)
def meas(a, n=60):
    out=[]
    for t0 in np.arange(0.1,1.9,0.3):
        x=a[0,int(t0*SR):int((t0+0.3)*SR)]; out.append(round(1200*np.log2(f0_precise(x,guess=nf(n))/nf(n)),2))
    return out
B=dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1)
for fx in [0,0,1,1,0.5,0.25,0.75]:
    h.init(**B, vco_2_fine_tune_cents=fx); a=h.note(60,100,0.05,2.0,0.1); print('fine',fx,h.get('vco_2_fine_tune_cents'),meas(a))
for mt in [0,1,0.5]:
    h.init(master_tune_hz=mt); a=h.note(60,100,0.05,2.0,0.1); print('mt',mt,meas(a))
    a=h.note(60,100,0.05,2.0,0.1); print('mt again',mt,meas(a))