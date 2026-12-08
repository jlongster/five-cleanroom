from five import *
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
h=Host(); h.init()
a=h.note(60,100,0.05,1.0,0.3)
seg=a[:, int(0.3*SR):int(1.0*SR)]
for ch in range(2):
    x=seg[ch]; n=len(x); X=np.abs(np.fft.rfft(x*np.hanning(n))); f=np.fft.rfftfreq(n,1/SR)
    pk,_=signal.find_peaks(db(X), prominence=20)
    top=pk[np.argsort(X[pk])[::-1][:15]]
    print(ch, sorted([(round(f[i],1), round(db(X[i])-db(X.max()),1)) for i in top]))
fig,ax=plt.subplots(2,1,figsize=(10,6))
ax[0].plot(a[0,int(0.5*SR):int(0.5*SR)+800]); ax[0].plot(a[1,int(0.5*SR):int(0.5*SR)+800])
x=seg[0]; X=np.abs(np.fft.rfft(x*np.hanning(len(x)))); f=np.fft.rfftfreq(len(x),1/SR)
ax[1].semilogx(f,db(X)); ax[1].set_xlim(20,24000)
plt.savefig('sanity.png',dpi=80)