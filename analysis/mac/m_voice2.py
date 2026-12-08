from five import *
import json, sys
h = Host(); R = {}
def nf(n): return 440 * 2 ** ((n - 69) / 12)
def cents(f, r): return 1200 * np.log2(f / r)
def track(x, t0, t1, win=0.02, hop=0.002, guess=None):
    out = []
    for t in np.arange(t0, t1, hop):
        seg = x[int(t * SR):int((t + win) * SR)]
        X = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), 16 * len(seg))); fr = np.fft.rfftfreq(16 * len(seg), 1 / SR)
        m = (fr > 50) & (fr < 2000); f = fr[m][np.argmax(X[m])]
        out.append((t + win / 2, 69 + 12 * np.log2(f / 440)))
    return np.array(out)
what = sys.argv[1]
if what == 'glide':
    rows = []; tr = {}
    for g in (0.5, 0.7, 0.9, 1.0):
        for mode in ('poly_sep', 'unison', 'unison_sep', 'unison_legato', 'unison_legato_sep', 'poly_legato_sep'):
            h.init(glide_s=g, unison=int('unison' in mode), legato=int('legato' in mode), detune=0.0)
            d = float(h.get('glide_s'))
            if mode.endswith('sep'): ev = [(0.05, 'on', 48, 100), (0.5, 'off', 48), (0.6, 'on', 60, 100), (3.5, 'off', 60)]
            else: ev = [(0.05, 'on', 48, 100), (0.6, 'on', 60, 100), (3.5, 'off', 60), (3.5, 'off', 48)]
            a = h.render(ev, 3.6); T = track(a[0], 0.4, min(0.6 + 2.5 * d + 0.2, 3.4))
            tt = T[:, 0] - 0.6; ss = T[:, 1]; mm = tt > 0
            def tc(v):
                ok = mm & (ss >= v); return float(tt[np.argmax(ok)]) if ok.any() else None
            rows.append(dict(mode=mode, knob=g, display=d, note_before=float(np.median(ss[(tt > -0.15) & (tt < -0.02)])), note_at_0=float(ss[mm][0]),
                             t50=tc(54), t90=tc(58.8), t99=tc(59.9)))
            tr[f'{mode}_{g}'] = T.tolist(); print(rows[-1])
    for iv in (6, 12, 24):
        h.init(glide_s=0.8, unison=1, detune=0); d = float(h.get('glide_s'))
        a = h.render([(0.05, 'on', 48, 100), (0.6, 'on', 48 + iv, 100), (3.0, 'off', 48 + iv), (3.0, 'off', 48)], 3.1)
        T = track(a[0], 0.4, 2.5); tt = T[:, 0] - 0.6; ss = T[:, 1]; mm = tt > 0
        rows.append(dict(mode=f'interval{iv}', display=d, t50=float(tt[mm][np.argmax(ss[mm] >= 48 + iv / 2)]), t90=float(tt[mm][np.argmax(ss[mm] >= 48 + 0.9 * iv)])))
        print(rows[-1])
    json.dump(dict(rows=rows, traces=tr), open('out/voice/glide2.json', 'w'))
if what == 'pervoice':
    # per-voice static offsets: allocate voice i by first playing i short notes
    res = {}
    def on_voice(i, cfg, note=60, dur=1.5, measure=None):
        h.init(**cfg)
        pre = [(0.02 + 0.03 * j, 'on', 30 + j, 1) for j in range(i)] + [(0.035 + 0.03 * j, 'off', 30 + j) for j in range(i)]
        t0 = 0.4; a = h.render(pre + [(t0, 'on', note, 100), (t0 + dur, 'off', note)], t0 + dur + 0.6)
        return a, t0
    for disp in (0.0, 0.25, 0.5, 1.0):
        vals = []
        for i in range(5):
            a, t0 = on_voice(i, dict(oscillators_pitch_dispersion=disp))
            vals.append(round(cents(f0_precise(a[0, int((t0 + .3) * SR):int((t0 + 1.4) * SR)], guess=nf(60)), nf(60)), 3))
        res[f'pitch_disp_{disp}'] = dict(display=h.get('oscillators_pitch_dispersion'), cents=vals); print('pitch', disp, vals)
    # osc B separately: are A and B offsets different?
    for disp in (1.0,):
        vals = []
        for i in range(5):
            a, t0 = on_voice(i, dict(oscillators_pitch_dispersion=disp, sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_saw=1))
            vals.append(round(cents(f0_precise(a[0, int((t0 + .3) * SR):int((t0 + 1.4) * SR)], guess=nf(60)), nf(60)), 3))
        res['pitch_disp_1.0_oscB'] = vals; print('pitchB', vals)
    # pitch dispersion: does offset change with note?
    vals = []
    for n in (36, 60, 84):
        a, t0 = on_voice(2, dict(oscillators_pitch_dispersion=1.0), note=n)
        a0, _ = on_voice(2, dict(oscillators_pitch_dispersion=0.0), note=n)
        c1 = cents(f0_precise(a[0, int((t0 + .3) * SR):int((t0 + 1.4) * SR)], guess=nf(n)), nf(n)); c0 = cents(f0_precise(a0[0, int((t0 + .3) * SR):int((t0 + 1.4) * SR)], guess=nf(n)), nf(n))
        vals.append(dict(note=n, offset_cents=round(c1 - c0, 3)))
    res['pitch_disp_vs_note_voice2'] = vals; print(vals)
    for par, cfg, kind in (('filter_cutoff_dispersion', dict(sawon1=0, vco_1_level=0, filter_frequency_hz=0.6, filter_resonance=1.0), 'f'),
                           ('oscillators_pulse_width_dispersion', dict(sawon1=0, vco_1_square=1), 'duty'),
                           ('level_dispersion', dict(), 'rms'),
                           ('envelope_times_dispersion', dict(vca_release_s=0.6), 'rel'),
                           ('filter_resonance_dispersion', dict(filter_frequency_hz=0.7, filter_resonance=0.6), 'rms'),
                           ('modulations_dispersion', dict(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.55), 'lfo')):
        for disp in (0.0, 0.5, 1.0):
            vals = []
            for i in range(5):
                c = dict(cfg); c[par] = disp
                a, t0 = on_voice(i, c, note=72 if kind == 'lfo' else 60)
                x = a[0, int((t0 + .3) * SR):int((t0 + 1.4) * SR)]
                if kind == 'f': v = f0_precise(x)
                elif kind == 'duty':
                    f = f0_precise(x, guess=nf(60)); ph = (np.arange(len(x)) * f / SR) % 1; idx = (ph * 1024).astype(int)
                    w = np.bincount(idx, weights=x, minlength=1024) / np.maximum(np.bincount(idx, minlength=1024), 1); v = float(np.mean(w > 0.5 * (w.max() + w.min())))
                elif kind == 'rms': v = rms(x)
                elif kind == 'rel':
                    e = env_rms(a[0], win=0.01); i0 = int((t0 + 1.5) * SR); ref = e[i0 - 2000]; v = float(np.argmax(e[i0:] / ref < 0.1) / SR)
                elif kind == 'lfo':
                    from m_mod_helpers import inst_freq_saw
                    tm, fr = inst_freq_saw(x); st = 12 * np.log2(fr / nf(72)); v = float(st.max() - st.min())
                vals.append(round(float(v), 5))
            res[f'{par}_{disp}'] = dict(display=h.get(par), vals=vals); print(par, disp, vals)
    json.dump(res, open('out/voice/pervoice.json', 'w'), indent=1)