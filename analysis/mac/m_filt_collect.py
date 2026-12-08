"""Filter data collection: noise PSDs vs cutoff/resonance; self-oscillation; key tracking; env amount."""
from five import *
import json, os, sys
os.makedirs('out/filt', exist_ok=True)
h = Host()
def nf(n, tune=440.0): return tune * 2 ** ((n - 69) / 12)
def seg(a, t0, t1, ch=0): return a[ch, int(t0 * SR):int(t1 * SR)]
N0 = dict(sawon1=0, vco_1_level=0, noise_level=1)
NP = 4096
def noise_psd(dur=6.0, note=60, **kv):
    h.init(**N0); h.set(**kv); a = h.note(note, 100, 0.05, dur, 0.02); x = seg(a, 0.3, dur)
    f, P = psd(x, nper=NP); return f, P, rms(x)
what = sys.argv[1]
if what == 'cutoff':
    knobs = np.linspace(0, 1, 41); Ps = []; disp = []; rr = []
    for k in knobs:
        f, P, r = noise_psd(filter_frequency_hz=k); Ps.append(P); disp.append(h.get('filter_frequency_hz')); rr.append(r)
    np.savez('out/filt/cutoff_sweep.npz', f=f, P=np.array(Ps), knobs=knobs, disp=np.array(disp), rms=np.array(rr))
if what == 'res':
    out = {}
    for ck in (0.4, 0.55, 0.7, 0.85):
        Ps = []; disp = []
        for rk in np.linspace(0, 1, 21):
            f, P, r = noise_psd(filter_frequency_hz=ck, filter_resonance=rk); Ps.append(P); disp.append(h.get('filter_resonance'))
        out[str(ck)] = np.array(Ps)
    np.savez('out/filt/res_sweep.npz', f=f, ck=np.array([0.4, 0.55, 0.7, 0.85]), rk=np.linspace(0, 1, 21), disp=np.array(disp), **{f'P_{k}': v for k, v in out.items()})
if what == 'selfosc':
    R = {}
    # threshold: res sweep with no input at cutoff knob 0.7
    rows = []
    for rk in np.linspace(0.6, 1, 21):
        h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.7, filter_resonance=rk)
        a = h.note(60, 100, 0.05, 3.0, 0.05); x = seg(a, 2.0, 3.0)
        rows.append(dict(res_knob=float(rk), display=h.get('filter_resonance'), rms=rms(x), f=float(f0_precise(x)) if rms(x) > 1e-4 else None))
        print('thr', rows[-1])
    R['threshold_noinput'] = rows
    # with a tiny bit of noise as input
    rows = []
    for rk in np.linspace(0.6, 1, 21):
        h.init(sawon1=0, vco_1_level=0, noise_level=0.05, filter_frequency_hz=0.7, filter_resonance=rk)
        a = h.note(60, 100, 0.05, 3.0, 0.05); x = seg(a, 1.0, 3.0)
        rows.append(dict(res_knob=float(rk), rms=rms(x)))
    R['threshold_tinynoise'] = rows
    # freq/amp of self-oscillation vs cutoff knob (res=10)
    rows = []
    for k in np.linspace(0, 1, 41):
        h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=k, filter_resonance=1.0)
        a = h.note(60, 100, 0.05, 4.0, 0.05); x = seg(a, 2.0, 4.0)
        if rms(x) > 1e-5:
            X = np.abs(np.fft.rfft(x * np.hanning(len(x)))); fr = np.fft.rfftfreq(len(x), 1 / SR)
            fp = fr[np.argmax(X[2:]) + 2]; fo = f0_precise(x, guess=fp); H = harmonics(x, fo, n=5)
            rows.append(dict(knob=float(k), display=h.get('filter_frequency_hz'), f=float(fo), rms=rms(x), peak=float(np.abs(x).max()),
                             h2=float(db(H[1]) - db(H[0])), h3=float(db(H[2]) - db(H[0]))))
        else:
            rows.append(dict(knob=float(k), display=h.get('filter_frequency_hz'), f=None, rms=rms(x)))
        print('so', rows[-1])
    R['selfosc_vs_cutoff'] = rows
    # onset time of self-oscillation
    h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.7, filter_resonance=1.0)
    a = h.note(60, 100, 0.05, 3.0, 0.05); e = env_rms(a[0], win=0.005)
    R['selfosc_onset_env'] = [float(v) for v in e[:int(3 * SR):480]]
    # key tracking via self-oscillation
    rows = []
    for kf in (0, 1):
        for n in range(24, 109, 6):
            h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.6, filter_resonance=1.0, filter_key_follow=kf)
            a = h.note(n, 100, 0.05, 3.0, 0.05); x = seg(a, 1.5, 3.0)
            if rms(x) < 1e-5: rows.append(dict(kf=kf, note=n, f=None)); continue
            X = np.abs(np.fft.rfft(x * np.hanning(len(x)))); fr = np.fft.rfftfreq(len(x), 1 / SR)
            fo = f0_precise(x, guess=fr[np.argmax(X[2:]) + 2]); rows.append(dict(kf=kf, note=n, f=float(fo), rms=rms(x)))
            print('kt', rows[-1])
    R['keytrack_selfosc'] = rows
    # envelope amount via self-osc (env held at sustain=1)
    rows = []
    for base in (0.3, 0.5):
        for ek in np.linspace(0, 1, 11):
            h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=base, filter_resonance=1.0, filter_envelope_modulation=ek)
            a = h.note(60, 100, 0.05, 3.0, 0.05); x = seg(a, 1.5, 3.0)
            if rms(x) < 1e-5: rows.append(dict(base=base, env_knob=float(ek), f=None)); continue
            X = np.abs(np.fft.rfft(x * np.hanning(len(x)))); fr = np.fft.rfftfreq(len(x), 1 / SR)
            fo = f0_precise(x, guess=fr[np.argmax(X[2:]) + 2]); rows.append(dict(base=base, env_knob=float(ek), display=h.get('filter_envelope_modulation'), f=float(fo), rms=rms(x)))
            print('env', rows[-1])
    R['envamt_selfosc'] = rows
    json.dump(R, open('out/filt/selfosc.json', 'w'), indent=1)