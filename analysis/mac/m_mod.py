"""Modulation: LFO, wheel, poly-mod."""
from five import *
import json, os, sys
os.makedirs('out/mod', exist_ok=True)
h = Host(); R = {}
def nf(n, tune=440.0): return tune * 2 ** ((n - 69) / 12)
def inst_freq_saw(x, sr=SR):
    """per-cycle frequency from falling edges of a saw (interpolated crossing of mid-level on the reset)."""
    d = np.diff(x); thr = 0.4 * d.min()
    idx = np.where(d < thr)[0]
    if len(idx) < 3: return np.array([]), np.array([])
    g = np.r_[True, np.diff(idx) > 3]; starts = idx[g]
    # zero crossing near each start
    tz = []
    for i in starts:
        lo = max(i - 3, 0); seg = x[lo:i + 6]; mid = 0.5 * (seg.max() + seg.min())
        j = np.where((seg[:-1] >= mid) & (seg[1:] < mid))[0]
        if len(j): j = j[0]; tz.append(lo + j + (seg[j] - mid) / (seg[j] - seg[j + 1]))
    tz = np.array(tz); fr = 1 / np.diff(tz) * sr; tm = (tz[:-1] + tz[1:]) / 2 / sr
    return tm, fr
what = sys.argv[1]
if what == 'lfo':
    # LFO rate vs knob, via osc A FM with mod wheel full
    rows = []; shapes = {}
    for k in np.linspace(0, 1, 21):
        h.init(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=k)
        disp = float(h.get('lfo_rate_unsynced_hz'))
        T = min(max(6 / disp, 2.0), 140)
        a = h.note(72, 100, 0.05, T, 0.05); tm, fr = inst_freq_saw(a[0])
        st = 12 * np.log2(fr / nf(72))
        # LFO frequency from semitone trace
        m = tm > 0.1
        y = st[m] - st[m].mean(); t = tm[m]
        tt = np.linspace(t[0], t[-1], 8192); yy = np.interp(tt, t, y)
        F = np.abs(np.fft.rfft(yy * np.hanning(len(yy)), 8 * len(yy))); ff = np.fft.rfftfreq(8 * len(yy), tt[1] - tt[0])
        fl = ff[np.argmax(F[1:]) + 1]
        rows.append(dict(knob=float(k), display=disp, f_meas=float(fl), dev_pp_semis=float(st[m].max() - st[m].min()), center_semis=float(np.median(st[m]))))
        print('rate', rows[-1])
    R['rate'] = rows
    # shapes via lfo_lfo_waveform (7 choices) & toggles, at 2 Hz-ish knob .55
    for wv in range(7):
        x = wv / 6
        h.init(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.55, lfo_lfo_waveform=x, lfo_triangle=0)
        nm = h.get('lfo_lfo_waveform')
        a = h.note(72, 100, 0.05, 4.0, 0.05); tm, fr = inst_freq_saw(a[0]); st = 12 * np.log2(fr / nf(72))
        shapes[f'sel{wv}_{nm}'] = dict(t=tm.tolist(), semis=st.tolist(), toggles=[h.get('lfo_ramp'), h.get('lfo_triangle'), h.get('lfo_square')])
        print('shape', wv, nm, round(st.min(), 3), round(st.max(), 3), [h.get('lfo_ramp'), h.get('lfo_triangle'), h.get('lfo_square')])
    for nm, cfg in (('toggle_ramp', dict(lfo_ramp=1, lfo_triangle=0, lfo_square=0)), ('toggle_tri', dict(lfo_ramp=0, lfo_triangle=1, lfo_square=0)),
                    ('toggle_square', dict(lfo_ramp=0, lfo_triangle=0, lfo_square=1)), ('toggle_tri+square', dict(lfo_ramp=0, lfo_triangle=1, lfo_square=1)),
                    ('toggle_all', dict(lfo_ramp=1, lfo_triangle=1, lfo_square=1)), ('toggle_none', dict(lfo_ramp=0, lfo_triangle=0, lfo_square=0))):
        h.init(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.55, **cfg)
        a = h.note(72, 100, 0.05, 4.0, 0.05); tm, fr = inst_freq_saw(a[0]); st = 12 * np.log2(fr / nf(72))
        shapes[nm] = dict(t=tm.tolist(), semis=st.tolist(), sel=h.get('lfo_lfo_waveform'))
        print('shape', nm, round(st.min(), 3), round(st.max(), 3), h.get('lfo_lfo_waveform'))
    json.dump(shapes, open('out/mod/lfo_shapes.json', 'w'))
    # depth vs mod wheel (tri)
    rows = []
    for mw in np.linspace(0, 1, 11):
        h.init(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=mw, lfo_rate_unsynced_hz=0.55)
        a = h.note(72, 100, 0.05, 3.0, 0.05); tm, fr = inst_freq_saw(a[0]); st = 12 * np.log2(fr / nf(72)); m = tm > 0.3
        rows.append(dict(wheel=float(mw), pp_semis=float(st[m].max() - st[m].min()), mean=float(st[m].mean())))
        print('wheel', rows[-1])
    R['wheel_depth_freq'] = rows
    # CC1 equivalence
    h.init(mw_lfo_vco_1_frequency_modulation=1, lfo_rate_unsynced_hz=0.55)
    a = h.render([(0.0, 'cc', 1, 127), (0.05, 'on', 72, 100), (3.0, 'off', 72)], 3.1)
    tm, fr = inst_freq_saw(a[0]); st = 12 * np.log2(fr / nf(72)); m = tm > 0.3; R['cc1_127_pp'] = float(st[m].max() - st[m].min()); print('cc1', R['cc1_127_pp'])
    # LFO phase at note on: retrigger? two notes
    h.init(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.45)
    traces = []
    for i in range(3):
        a = h.note(72, 100, 0.05, 1.5, 0.05); tm, fr = inst_freq_saw(a[0]); traces.append([float(v) for v in 12 * np.log2(fr[:40] / nf(72))])
    R['lfo_phase_at_noteon_first_cycles'] = traces; print('phase', [round(t[0], 2) for t in traces])
    # noise mix (lfo_modwheel_modulation_source): 0 = LFO, 1 = noise?
    rows = []
    for mix in (0, 0.25, 0.5, 0.75, 1.0):
        h.init(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.55, lfo_modwheel_modulation_source=mix)
        a = h.note(72, 100, 0.05, 3.0, 0.05); tm, fr = inst_freq_saw(a[0]); st = 12 * np.log2(fr / nf(72)); m = tm > 0.3
        rows.append(dict(mix=mix, std=float(st[m].std()), pp=float(st[m].max() - st[m].min()), d_std=float(np.diff(st[m]).std())))
        print('mix', rows[-1])
    R['source_mix'] = rows
    # LFO -> PW (osc A pulse), measure duty over time
    for dest, cfg in (('pwA', dict(sawon1=0, vco_1_square=1, mw_lfo_vco_1_pulse_width_modulation=1)),):
        for pw in (0.25, 0.5):
            h.init(**cfg, mod_wheel=1.0, lfo_rate_unsynced_hz=0.45, vco_1_pulse_width=pw)
            a = h.note(60, 100, 0.05, 4.0, 0.05); x = a[0]
            per = int(round(SR / nf(60)))
            # duty per cycle: fraction above (max+min)/2 over sliding windows of 1 period
            hi = (x > 0).astype(float)
            n = len(x) // per; duty = [float(np.mean(x[i * per:(i + 1) * per] > 0.5 * (x[i * per:(i + 1) * per].max() + x[i * per:(i + 1) * per].min()))) for i in range(n)]
            R[f'lfo_pw_{pw}'] = duty; print('pw', pw, round(min(duty[20:]), 3), round(max(duty[20:]), 3))
    # LFO -> filter: self-osc filter frequency
    h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.6, filter_resonance=1.0, filter_lfo_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.45)
    a = h.note(60, 100, 0.05, 6.0, 0.05)
    from scipy.signal import hilbert
    y = hilbert(a[0] - a[0].mean()); ph = np.unwrap(np.angle(y)); f = np.gradient(ph) * SR / 2 / np.pi
    from scipy.ndimage import uniform_filter1d
    f = uniform_filter1d(f, 960)[int(1 * SR):int(6 * SR)]
    R['lfo_filter_oct_pp'] = float(np.log2(f.max() / f.min())); R['lfo_filter_center'] = float(np.exp(np.mean(np.log(f))))
    print('lfo->filter oct pp', R['lfo_filter_oct_pp'], R['lfo_filter_center'])
    # does the filter LFO amount depend on wheel?
    h.set(mod_wheel=0.0); a = h.note(60, 100, 0.05, 6.0, 0.05)
    y = hilbert(a[0] - a[0].mean()); ph = np.unwrap(np.angle(y)); f = uniform_filter1d(np.gradient(ph) * SR / 2 / np.pi, 960)[int(1 * SR):int(6 * SR)]
    R['lfo_filter_oct_pp_wheel0'] = float(np.log2(f.max() / f.min())); print('wheel0', R['lfo_filter_oct_pp_wheel0'])
    json.dump(R, open('out/mod/lfo.json', 'w'), indent=1)
if what == 'poly':
    # Poly-mod filter env -> freq A; amount param 'filter_envelope' 0..10, dest switch freq_1
    rows = []
    for amt in np.linspace(0, 1, 11):
        h.init(freq_1=1, filter_envelope=amt, vcf_sustain=1.0)
        a = h.note(48, 100, 0.05, 1.0, 0.05); x = a[0, int(0.3 * SR):int(1.0 * SR)]
        X = np.abs(np.fft.rfft(x * np.hanning(len(x)))); fr = np.fft.rfftfreq(len(x), 1 / SR); f0 = f0_precise(x, guess=fr[np.argmax(X[5:]) + 5])
        tm, fi = inst_freq_saw(a[0, int(0.3 * SR):int(1.0 * SR)])
        fe = np.median(fi) if len(fi) else f0
        rows.append(dict(knob=float(amt), display=h.get('filter_envelope'), f=float(fe), semis=float(12 * np.log2(fe / nf(48)))))
        print('pm env->freqA', rows[-1])
    R['pm_env_freqA'] = rows
    # does filter-env amount knob (filter_envelope_modulation) scale it? (sustain=1)
    h.init(freq_1=1, filter_envelope=0.3, vcf_sustain=0.5); a = h.note(48, 100, 0.05, 1.0, 0.05)
    tm, fi = inst_freq_saw(a[0, int(0.3 * SR):int(1.0 * SR)]); R['pm_env_freqA_sus0.5_amt3'] = float(12 * np.log2(np.median(fi) / nf(48))); print('sus .5', R['pm_env_freqA_sus0.5_amt3'])
    # Osc B -> freq A: FM. measure spectrum sidebands with B at fixed ratio, B wave = tri (and saw)
    rows = []
    for bw in ('tri', 'saw', 'square'):
        for amt in (0.0, 0.05, 0.1, 0.2, 0.4):
            cfg = dict(freq_1=1, osc_2=amt, vco_2_level=0, vco_2_triangle=int(bw == 'tri'), vco_2_saw=int(bw == 'saw'), vco_2_square=int(bw == 'square'))
            h.init(**cfg); a = h.note(48, 100, 0.05, 2.0, 0.05); x = a[0, int(0.3 * SR):int(2.0 * SR)]
            # instantaneous freq per cycle relative to B: use dev of A freq over B cycle; simpler: report spectrum centroid and the fold
            tm, fi = inst_freq_saw(x)
            rows.append(dict(bwave=bw, knob=amt, display=h.get('osc_2'), fi_min=float(fi.min()) if len(fi) else None, fi_max=float(fi.max()) if len(fi) else None, n=len(fi)))
            print('pm B->A', rows[-1])
    R['pm_B_freqA_coarse'] = rows
    # slow measurement: B in Lo-Freq mode as modulator (tri), measure A's freq swing in semitones vs amount
    rows = []
    for amt in np.linspace(0, 1, 11):
        h.init(freq_1=1, osc_2=amt, vco_2_level=0, vco_2_triangle=1, vco_2_lfo_mode=1, vco_2_frequency_semitones=0.4)
        a = h.note(72, 100, 0.05, 3.0, 0.05); tm, fi = inst_freq_saw(a[0])
        if len(fi) < 10: rows.append(dict(knob=float(amt), semis_min=None)); continue
        st = 12 * np.log2(fi / nf(72)); m = tm > 0.3
        rows.append(dict(knob=float(amt), display=h.get('osc_2'), semis_min=float(st[m].min()), semis_max=float(st[m].max())))
        print('pm Blofreq->A', rows[-1])
    R['pm_B_freqA_semis'] = rows
    # B -> PW A, env -> PW A
    for src, cfg in (('env', dict(filter_envelope=0.5, vcf_sustain=1.0)), ('oscB', dict(osc_2=0.5, vco_2_triangle=1, vco_2_lfo_mode=1, vco_2_frequency_semitones=0.4, vco_2_level=0))):
        h.init(sawon1=0, vco_1_square=1, pulse_width_1=1, **cfg); a = h.note(60, 100, 0.05, 3.0, 0.05); x = a[0]
        per = int(round(SR / nf(60))); n = len(x) // per
        duty = [float(np.mean(x[i * per:(i + 1) * per] > 0.5 * (x[i * per:(i + 1) * per].max() + x[i * per:(i + 1) * per].min()))) for i in range(n)]
        R[f'pm_{src}_pwA_duty'] = duty; print('pm pw', src, round(np.min(duty[30:-30]), 3), round(np.max(duty[30:-30]), 3))
    # env -> PW amount sweep
    rows = []
    for amt in np.linspace(0, 1, 11):
        h.init(sawon1=0, vco_1_square=1, pulse_width_1=1, filter_envelope=amt, vcf_sustain=1.0, vco_1_pulse_width=0.0 + 0.4948979616)
        a = h.note(48, 100, 0.05, 1.0, 0.05); x = a[0, int(0.3 * SR):int(1.0 * SR)]
        if rms(x) < 1e-4: rows.append(dict(knob=float(amt), duty=None, silent=True)); continue
        per = SR / nf(48); f0 = f0_precise(x, guess=nf(48)); ph = (np.arange(len(x)) * f0 / SR) % 1
        w = np.bincount((ph * 1024).astype(int), weights=x, minlength=1024) / np.maximum(np.bincount((ph * 1024).astype(int), minlength=1024), 1)
        rows.append(dict(knob=float(amt), duty=float(np.mean(w > 0.5 * (w.max() + w.min())))))
        print('pm env->pw', rows[-1])
    R['pm_env_pwA'] = rows
    # poly-mod -> filter: env and osc B, via self-osc filter freq
    from scipy.signal import hilbert
    from scipy.ndimage import uniform_filter1d
    rows = []
    for amt in np.linspace(0, 1, 6):
        h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.45, filter_resonance=1.0, filter_cutoff=1, filter_envelope=amt, vcf_sustain=1.0)
        a = h.note(60, 100, 0.05, 2.0, 0.05); x = a[0, int(1.0 * SR):int(2.0 * SR)]
        f = f0_precise(x) if rms(x) > 1e-4 else None
        rows.append(dict(knob=float(amt), f=f, oct=float(np.log2(f / 147.4)) if f else None)); print('pm env->filter', rows[-1])
    R['pm_env_filter'] = rows
    rows = []
    for amt in np.linspace(0, 1, 6):
        h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.55, filter_resonance=1.0, filter_cutoff=1, osc_2=amt, vco_2_triangle=1, vco_2_lfo_mode=1, vco_2_frequency_semitones=0.4, vco_2_level=0)
        a = h.note(72, 100, 0.05, 4.0, 0.05); x = a[0]
        y = hilbert(x - x.mean()); ph = np.unwrap(np.angle(y)); f = uniform_filter1d(np.gradient(ph) * SR / 2 / np.pi, 960)[int(1 * SR):int(4 * SR)]
        rows.append(dict(knob=float(amt), oct_min=float(np.log2(f.min() / 290.9)), oct_max=float(np.log2(f.max() / 290.9)))); print('pm B->filter', rows[-1])
    R['pm_B_filter'] = rows
    json.dump(R, open('out/mod/poly.json', 'w'), indent=1)