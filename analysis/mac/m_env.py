"""Envelope measurements: amp env via tri carrier + Hilbert; filter env via self-oscillating filter frequency."""
from five import *
import json, os, sys
from scipy.signal import hilbert, butter, sosfiltfilt
os.makedirs('out/env', exist_ok=True)
h = Host()
def nf(n, tune=440.0): return tune * 2 ** ((n - 69) / 12)
CAR = dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_triangle=1)
NOTE = 108
def amp_env(a):
    x = a[0]; sos = butter(4, [2500, 6000], 'bandpass', fs=SR, output='sos'); y = sosfiltfilt(sos, x)
    return np.abs(hilbert(y))
def times(e, t, lo=0.1, hi=0.9):
    pk = e.max(); i_lo = np.argmax(e >= lo * pk); i_hi = np.argmax(e >= hi * pk); return t[i_lo], t[i_hi]
what = sys.argv[1]
R = {}
T_ON = 0.1
if what == 'amp':
    # reference sustain amplitude
    h.init(**CAR); a = h.note(NOTE, 100, T_ON, 1.0, 0.1); e = amp_env(a); ref = np.median(e[int(0.5 * SR):int(1.0 * SR)])
    R['ref_amp'] = float(ref)
    # Onset latency with min attack
    t = np.arange(len(e)) / SR
    R['min_attack_trace'] = dict(t_ms=list(np.round((t[int(0.095 * SR):int(0.115 * SR)] - T_ON) * 1000, 3)), e=list(np.round(e[int(0.095 * SR):int(0.115 * SR)] / ref, 4)))
    # ATTACK sweep
    rows = []; traces = {}
    for k in np.linspace(0, 1, 21):
        h.init(**CAR, vca_attack_s=k)
        disp = float(h.get('vca_attack_s'))
        L = min(max(3 * disp + 0.3, 0.5), 120)
        a = h.note(NOTE, 100, T_ON, L, 0.05); e = amp_env(a) / ref; t = np.arange(len(e)) / SR - T_ON
        pk_i = np.argmax(e[:int((T_ON + L) * SR)]); pk = e[pk_i]
        t10 = t[np.argmax(e >= 0.1)]; t90 = t[np.argmax(e >= 0.9)]; t50 = t[np.argmax(e >= 0.5)]; t99 = t[np.argmax(e >= 0.99)]
        t0 = t[np.argmax(e >= 0.01)]
        rows.append(dict(knob=float(k), display=disp, t01=float(t0), t10=float(t10), t50=float(t50), t90=float(t90), t99=float(t99), t_peak=float(t[pk_i]), peak=float(pk)))
        dec = max(1, int(len(e) / 2000)); traces[f'{k:.2f}'] = dict(t=t[::dec].tolist(), e=e[::dec].tolist())
        print('A', rows[-1])
    R['attack'] = rows; json.dump(traces, open('out/env/amp_attack_traces.json', 'w'))
    # DECAY sweep (sustain 0)
    rows = []; traces = {}
    for k in np.linspace(0, 1, 21):
        h.init(**CAR, vca_decay_s=k, vca_sustain=0)
        disp = float(h.get('vca_decay_s'))
        L = min(max(1.5 * disp + 0.3, 0.5), 130)
        a = h.note(NOTE, 100, T_ON, L, 0.05); e = amp_env(a) / ref; t = np.arange(len(e)) / SR - T_ON
        ed = db(e)
        def tcross(lvl):
            i = np.where((ed[:-1] > lvl) & (ed[1:] <= lvl) & (t[:-1] > 0))[0]; return float(t[i[0]]) if len(i) else None
        rows.append(dict(knob=float(k), display=disp, **{f't_m{abs(l)}db': tcross(l) for l in (-1, -3, -6, -10, -20, -40, -60, -80)}))
        dec = max(1, int(len(e) / 3000)); traces[f'{k:.2f}'] = dict(t=t[::dec].tolist(), e=e[::dec].tolist())
        print('D', rows[-1])
    R['decay'] = rows; json.dump(traces, open('out/env/amp_decay_traces.json', 'w'))
    # SUSTAIN sweep
    rows = []
    for k in np.linspace(0, 1, 21):
        h.init(**CAR, vca_sustain=k, vca_decay_s=0.2); a = h.note(NOTE, 100, T_ON, 1.5, 0.05); e = amp_env(a) / ref
        rows.append(dict(knob=float(k), display=h.get('vca_sustain'), level=float(np.median(e[int(1.0 * SR):int(1.5 * SR)]))))
        print('S', rows[-1])
    R['sustain'] = rows
    # RELEASE sweep (from sustain 1)
    rows = []; traces = {}
    for k in np.linspace(0, 1, 21):
        h.init(**CAR, vca_release_s=k)
        disp = float(h.get('vca_release_s'))
        L = min(max(1.5 * disp + 0.3, 0.5), 130)
        a = h.note(NOTE, 100, T_ON, 0.5, L); e = amp_env(a) / ref; t = np.arange(len(e)) / SR - (T_ON + 0.5)
        ed = db(e)
        def tcross(lvl):
            i = np.where((ed[:-1] > lvl) & (ed[1:] <= lvl) & (t[:-1] > 0))[0]; return float(t[i[0]]) if len(i) else None
        rows.append(dict(knob=float(k), display=disp, **{f't_m{abs(l)}db': tcross(l) for l in (-1, -3, -6, -10, -20, -40, -60, -80)}))
        dec = max(1, int(len(e) / 3000)); traces[f'{k:.2f}'] = dict(t=t[::dec].tolist(), e=e[::dec].tolist())
        print('R', rows[-1])
    R['release'] = rows; json.dump(traces, open('out/env/amp_release_traces.json', 'w'))
    # velocity
    rows = []
    for v in (1, 16, 32, 48, 64, 80, 96, 112, 127):
        h.init(**CAR); a = h.note(NOTE, v, T_ON, 0.6, 0.05); e = amp_env(a) / ref
        rows.append(dict(vel=v, level=float(np.median(e[int(0.4 * SR):int(0.6 * SR)]))))
    R['velocity'] = rows; print('vel', rows)
    # retrigger: legato note overlap & re-attack during release
    h.init(**CAR, vca_attack_s=0.6, vca_decay_s=0.6, vca_sustain=0.3, vca_release_s=0.6)
    a = h.render([(0.1, 'on', NOTE, 100), (1.5, 'off', NOTE), (1.7, 'on', NOTE, 100), (3.0, 'off', NOTE)], 4.5)
    e = amp_env(a) / ref; R['retrig_release'] = dict(t=list(np.arange(0, 4.5, 0.005)), e=[float(v) for v in e[::240]])
    a = h.render([(0.1, 'on', NOTE, 100), (1.0, 'on', NOTE - 12, 100), (1.05, 'off', NOTE), (2.5, 'off', NOTE - 12)], 3.5)
    h.set(legato=0)
    R['retrig_overlap_note'] = 'see retrig traces'
    json.dump(R, open('out/env/amp.json', 'w'), indent=1, default=float)
if what == 'filt':
    BASE = 0.45; AMT = 0.4  # cutoff knob, env amount knob (4.0)
    def fenv(a, f_base):
        x = a[0]; y = hilbert(x - x.mean()); ph = np.unwrap(np.angle(y)); f = np.gradient(ph) * SR / (2 * np.pi)
        from scipy.ndimage import uniform_filter1d
        f = uniform_filter1d(f, int(0.004 * SR))
        return f
    FB = dict(sawon1=0, vco_1_level=0, filter_frequency_hz=BASE, filter_resonance=1.0, filter_envelope_modulation=AMT)
    h.init(**dict(FB, filter_envelope_modulation=0)); a = h.note(60, 100, T_ON, 2.0, 0.05); f_base = f0_precise(a[0, int(1.0 * SR):int(2.0 * SR)])
    h.init(**FB); a = h.note(60, 100, T_ON, 2.0, 0.05); f_top = f0_precise(a[0, int(1.0 * SR):int(2.0 * SR)])
    R['f_base'] = f_base; R['f_top'] = f_top; R['octaves_full'] = float(np.log2(f_top / f_base))
    print(R)
    for seg_name, par, extra in (('release', 'vcf_release_s', dict(vca_release_s=1.0)),):
        rows = []; traces = {}
        for k in np.linspace(0.1, 0.9, 9):
            h.init(**FB, **extra); h.set(**{par: k}); disp = float(h.get(par))
            L = min(max(1.5 * disp + 0.5, 1.0), 60)
            if seg_name == 'release':
                a = h.note(60, 100, T_ON, 1.0, L); t0 = T_ON + 1.0
            else:
                a = h.note(60, 100, T_ON, L, 0.05); t0 = T_ON
            f = fenv(a, f_base); t = np.arange(len(f)) / SR - t0
            ev = np.log2(np.maximum(f, 1) / f_base) / R['octaves_full']
            dec = max(1, int(len(ev) / 2000)); traces[f'{k:.2f}'] = dict(t=t[::dec].tolist(), e=ev[::dec].tolist(), display=disp)
            print(seg_name, k, disp)
        json.dump(traces, open(f'out/env/filt_{seg_name}_traces.json', 'w'))
    json.dump(R, open('out/env/filt.json', 'w'), indent=1, default=float)