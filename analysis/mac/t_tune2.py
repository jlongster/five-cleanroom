from five import *
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
h=Host()
def nf(n): return 440*2**((n-69)/12)
B=dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1)
xs=np.linspace(0,1,121); c1=[];c2=[]
for x in xs:
    h.init(**B, vco_2_fine_tune_cents=x); a=h.note(60,100,0.05,0.8,0.05); c1.append(1200*np.log2(f0_precise(a[0,int(0.2*SR):int(0.8*SR)],guess=nf(60))/nf(60)))
for x in xs:
    h.init(master_tune_hz=x); a=h.note(60,100,0.05,0.8,0.05); c2.append(1200*np.log2(f0_precise(a[0,int(0.2*SR):int(0.8*SR)],guess=nf(60))/nf(60)))
print(np.round(c1,2).tolist()); print(np.round(c2,2).tolist())
fig,ax=plt.subplots(1,2,figsize=(12,4)); ax[0].plot(xs,c1,'.-'); ax[1].plot(xs,c2,'.-'); plt.savefig('t_fine.png',dpi=80)