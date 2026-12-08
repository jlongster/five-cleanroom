"""Voice measurements."""
from five import *
import json, os, sys
os.makedirs('out/voice', exist_ok=True)
h = Host(); R = {}
def nf(n, tune=440.0): return tune * 2 ** ((n - 69) / 12)
def cents(f, ref): return 1200 * np.log2(f / ref)
TRI = dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_triangle=1)
def peak_amp(x, f):
    t = np.arange(len(x)) / SR; w = np.hanning(len(x)); return float(2 * np.abs(np.sum(x * w * np.exp(-2j * np.pi * f * t))) / np.sum(w))
what = sys.argv[1]
if what == 'poly':
    rows = []
    for N in range(1, 17):
        notes = [40 + 4 * i for i in range(N)]
        h.init(**TRI)
        ev = [(0.05 + 0.01 * i, 'on', n, 100) for i, n in enumerate(notes)] + [(1.5, 'off', n) for n in notes]
        a = h.render(ev, 1.6); x = a[0, int(0.5 * SR):int(1.5 * SR)]
        amps = [peak_amp(x, nf(n) * 2 ** (0 / 1200)) for n in notes]
        rows.append(dict(N=N, rms=rms(x), sounding=int(sum(np.array(amps) > 0.1)), amps=[round(v, 3) for v in amps]))
        print('poly', N, rows[-1]['sounding'], rows[-1]['amps'])
    R['polyphony'] = rows
    # stealing order: play 1..N sequentially, all held
    for N in (6, 8, 9, 10):
        notes = [40 + 4 * i for i in range(N)]
        h.init(**TRI)
        ev = [(0.05 + 0.2 * i, 'on', n, 100) for i, n in enumerate(notes)] + [(0.05 + 0.2 * N + 0.6, 'off', n) for n in notes]
        a = h.render(ev, 0.05 + 0.2 * N + 0.7); t1 = 0.05 + 0.2 * N + 0.1
        x = a[0, int(t1 * SR):int((t1 + 0.4) * SR)]
        amps = [peak_amp(x, nf(n)) for n in notes]
        R[f'steal_seq_{N}'] = [round(v, 3) for v in amps]; print('steal', N, R[f'steal_seq_{N}'])
    # steal with released voices: notes released then new ones; does a releasing voice get stolen first?
    h.init(**TRI, vca_release_s=0.9)
    notes = [40 + 4 * i for i in range(8)]
    ev = [(0.05 + 0.1 * i, 'on', n, 100) for i, n in enumerate(notes)]
    ev += [(1.0, 'off', notes[3])]  # release the 4th note
    ev += [(1.2, 'on', 90, 100)]
    ev += [(2.5, 'off', n) for n in notes + [90]]
    a = h.render(ev, 2.6); x = a[0, int(1.4 * SR):int(1.9 * SR)]
    R['steal_prefers_released'] = {str(n): round(peak_amp(x, nf(n)), 3) for n in notes + [90]}; print('steal released', R['steal_prefers_released'])
    # steal fade: how fast is the stolen voice cut
    json.dump(R, open('out/voice/poly.json', 'w'), indent=1)
if what == 'alloc':
    # voice rotation & per-voice tuning with dispersion 0 and with pitch dispersion
    for disp in (0.0, 0.5, 1.0):
        h.init(oscillators_pitch_dispersion=disp)
        ev = []; T = 0.6
        for i in range(16): ev += [(0.05 + T * i, 'on', 60, 100), (0.05 + T * i + 0.5, 'off', 60)]
        a = h.render(ev, 0.05 + T * 16 + 0.1)
        cs = []
        for i in range(16):
            x = a[0, int((0.15 + T * i) * SR):int((0.5 + T * i) * SR)]; cs.append(round(cents(f0_precise(x, guess=nf(60)), nf(60)), 2))
        R[f'seq_same_note_disp{disp}'] = cs; print('seq', disp, h.get('oscillators_pitch_dispersion'), cs)
        # chord of 5 different notes repeated twice -> per-voice offsets
        ev = []; notes = [48, 52, 55, 59, 62]
        cs2 = []
        for rep in range(3):
            h.init(oscillators_pitch_dispersion=disp)
            a = h.render([(0.05, 'on', n, 100) for n in notes] + [(1.5, 'off', n) for n in notes], 1.6)
        # can't separate saws easily -> use sequential distinct notes instead
    # within-note drift with dispersion
    for disp in (0.0, 1.0):
        h.init(oscillators_pitch_dispersion=disp); a = h.note(60, 100, 0.05, 10.0, 0.05)
        cs = [round(cents(f0_precise(a[0, int(t * SR):int((t + 0.25) * SR)], guess=nf(60)), nf(60)), 3) for t in np.arange(0.2, 9.8, 0.25)]
        R[f'drift_disp{disp}'] = cs; print('drift', disp, 'min', min(cs), 'max', max(cs))
    # other dispersions: effects per note, sequential notes
    for par, meas in (('filter_cutoff_dispersion', 'selfosc'), ('oscillators_pulse_width_dispersion', 'duty'), ('level_dispersion', 'rms'),
                      ('envelope_times_dispersion', 'release'), ('filter_resonance_dispersion', 'res'), ('modulations_dispersion', 'lfo')):
        vals = []
        for i in range(8):
            if meas == 'selfosc': h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.6, filter_resonance=1.0)
            elif meas == 'duty': h.init(sawon1=0, vco_1_square=1)
            elif meas == 'rms': h.init()
            elif meas == 'release': h.init(vca_release_s=0.6, vca_decay_s=0.0)
            elif meas == 'res': h.init(sawon1=1, filter_frequency_hz=0.7, filter_resonance=0.6)
            elif meas == 'lfo': h.init(mw_lfo_vco_1_frequency_modulation=1, mod_wheel=1.0, lfo_rate_unsynced_hz=0.55)
            h.set(**{par: 1.0})
            # skip i voices first so allocation moves on
            pre = [(0.02 + 0.03 * j, 'on', 30 + j, 1) for j in range(i)] + [(0.04 + 0.03 * j, 'off', 30 + j) for j in range(i)]
            t0 = 0.4
            a = h.render(pre + [(t0, 'on', 60, 100), (t0 + 1.5, 'off', 60)], t0 + 2.5)
            x = a[0, int((t0 + 0.4) * SR):int((t0 + 1.5) * SR)]
            if meas == 'selfosc': v = f0_precise(x)
            elif meas == 'duty':
                f = f0_precise(x, guess=nf(60)); ph = (np.arange(len(x)) * f / SR) % 1; idx = (ph * 1024).astype(int)
                w = np.bincount(idx, weights=x, minlength=1024) / np.maximum(np.bincount(idx, minlength=1024), 1); v = float(np.mean(w > 0.5 * (w.max() + w.min())))
            elif meas == 'rms': v = rms(x)
            elif meas == 'release':
                e = env_rms(a[0], win=0.01); i0 = int((t0 + 1.5) * SR); ref = e[i0 - 2000]; ee = e[i0:] / ref; v = float(np.argmax(ee < 0.1) / SR)
            elif meas == 'res': v = rms(x)
            elif meas == 'lfo':
                from m_mod_helpers import inst_freq_saw
                tm, fr = inst_freq_saw(x); st = 12 * np.log2(fr / nf(60)); v = float(st.max() - st.min())
            vals.append(float(v))
        R[f'disp_{par}'] = vals; print(par, np.round(vals, 4))
    json.dump(R, open('out/voice/alloc.json', 'w'), indent=1)
if what == 'unison':
    for det in (0.0, 0.25, 0.5, 1.0):
        h.init(unison=1, detune=det)
        a = h.note(96, 100, 0.05, 8.0, 0.05); x = a[0, int(0.5 * SR):int(8.0 * SR)]
        N = len(x); X = np.abs(np.fft.rfft(x * np.blackman(N), 4 * N)); fr = np.fft.rfftfreq(4 * N, 1 / SR)
        m = (fr > nf(96) * 0.97) & (fr < nf(96) * 1.03)
        from scipy.signal import find_peaks
        pk, _ = find_peaks(X[m], height=X[m].max() * 0.05, distance=8)
        comps = sorted([(round(cents(fr[m][i], nf(96)), 2), round(float(X[m][i] / X[m].max()), 3)) for i in pk])
        R[f'unison_det{det}'] = dict(display=h.get('detune'), comps=comps, rms=rms(x), LRdiff=float(np.abs(a[0] - a[1]).max()))
        print('unison', det, h.get('detune'), comps, round(rms(x), 4), R[f'unison_det{det}']['LRdiff'])
    # unison: multiple keys -> note priority
    h.init(unison=1, detune=0.0)
    a = h.render([(0.05, 'on', 60, 100), (0.6, 'on', 64, 100), (1.2, 'on', 55, 100), (1.8, 'off', 55), (2.4, 'off', 64), (3.0, 'off', 60)], 3.2)
    prio = []
    for t in (0.3, 0.9, 1.5, 2.1, 2.7):
        x = a[0, int(t * SR):int((t + 0.25) * SR)]; f = f0_precise(x); prio.append(round(69 + 12 * np.log2(f / 440), 2))
    R['unison_priority_notes'] = prio; print('unison priority', prio, '(played 60, +64, +55, -55, -64)')
    # retrigger in unison when going back to held note
    json.dump(R, open('out/voice/unison.json', 'w'), indent=1)
if what == 'glide':
    from m_mod_helpers import inst_freq_saw
    rows = []; traces = {}
    for g in np.linspace(0, 1, 11):
        for leg, unis in ((0, 0), (0, 1), (1, 1)):
            h.init(glide_s=g, legato=leg, unison=unis)
            disp = float(h.get('glide_s'))
            ev = [(0.05, 'on', 48, 100), (0.6, 'off', 48), (0.6, 'on', 60, 100), (0.6 + disp * 3 + 0.5, 'off', 60)] if not unis else \
                 [(0.05, 'on', 48, 100), (0.6, 'on', 60, 100), (0.6 + disp * 3 + 0.5, 'off', 60), (0.6 + disp * 3 + 0.5, 'off', 48)]
            a = h.render(ev, 0.6 + disp * 3 + 0.6); tm, fr = inst_freq_saw(a[0]); st = 69 + 12 * np.log2(fr / 440)
            m = tm > 0.6; tt = tm[m] - 0.6; ss = st[m]
            def tcross(v):
                i = np.argmax(ss >= v); return float(tt[i]) if np.any(ss >= v) else None
            rows.append(dict(knob=float(g), display=disp, legato=leg, unison=unis, start_note=float(ss[0]) if len(ss) else None,
                             t10=tcross(48 + 1.2), t50=tcross(54), t90=tcross(58.8), t99=tcross(59.88)))
            traces[f'{g:.1f}_{leg}_{unis}'] = dict(t=tt.tolist(), note=ss.tolist())
            print('glide', rows[-1])
    R['glide'] = rows; json.dump(traces, open('out/voice/glide_traces.json', 'w'))
    # glide over 24 semitones vs 12 (constant time or constant rate?)
    h.init(glide_s=0.7, unison=1); disp = float(h.get('glide_s'))
    for iv in (12, 24, 6):
        a = h.render([(0.05, 'on', 48, 100), (0.6, 'on', 48 + iv, 100), (3.0, 'off', 48 + iv), (3.0, 'off', 48)], 3.1)
        tm, fr = inst_freq_saw(a[0]); st = 69 + 12 * np.log2(fr / 440); m = tm > 0.6; tt = tm[m] - 0.6; ss = st[m]
        R[f'glide_interval_{iv}'] = dict(t50=float(tt[np.argmax(ss >= 48 + iv / 2)]), t90=float(tt[np.argmax(ss >= 48 + 0.9 * iv)]))
        print('interval', iv, R[f'glide_interval_{iv}'])
    json.dump(R, open('out/voice/glide.json', 'w'), indent=1)
if what == 'level':
    rows = []
    for k in np.linspace(0, 1, 21):
        h.init(master_volume_db=k); a = h.note(48, 100, 0.05, 0.8, 0.05)
        rows.append(dict(knob=float(k), display=h.get('master_volume_db'), rms=rms(a[0, int(0.3 * SR):int(0.8 * SR)])))
    R['master_volume'] = rows; print([(r['display'], round(20 * np.log10(r['rms'] / rows[-1]['rms'] + 1e-12), 2)) for r in rows])
    # summing many voices: saws, check compression/clip
    rows = []
    for N in (1, 2, 4, 8):
        notes = [48 + 7 * i for i in range(N)]
        h.init(vco_2_level=1, vco_2_saw=1, vco_2_frequency_semitones=(0.13 + 24) / 60, noise_level=0)
        a = h.render([(0.05, 'on', n, 127) for n in notes] + [(1.5, 'off', n) for n in notes], 1.6)
        x = a[0, int(0.5 * SR):int(1.5 * SR)]; rows.append(dict(N=N, rms=rms(x), peak=float(np.abs(x).max())))
    R['sum_voices'] = rows; print(rows)
    # pitch bend range
    rows = []
    for rng in (1, 2, 7, 12):
        for b in (-1.0, 1.0):
            h.init(pitch_bend_range_semitones=(rng - 1) / 11, pitch_bend=(b + 1) / 2); a = h.note(60, 100, 0.05, 0.8, 0.05)
            f = f0_precise(a[0, int(0.3 * SR):int(0.8 * SR)], guess=nf(60 + b * rng)); rows.append(dict(range=rng, bend=b, disp=h.get('pitch_bend_range_semitones'), semis=float(12 * np.log2(f / nf(60)))))
    R['bend'] = rows; print(rows)
    # MIDI pitchwheel
    h.init(); a = h.render([(0.0, 'bend', 8191), (0.05, 'on', 60, 100), (0.8, 'off', 60)], 0.9)
    R['midi_bend_max_semis'] = float(12 * np.log2(f0_precise(a[0, int(0.3 * SR):int(0.8 * SR)], guess=nf(62)) / nf(60))); print('midi bend', R['midi_bend_max_semis'])
    # velocity -> filter? (velocity dest amounts all 0) and aftertouch
    h.init(filter_frequency_hz=0.6)
    lv = []
    for v in (1, 64, 127):
        a = h.note(48, v, 0.05, 0.8, 0.05); lv.append(rms(a[0, int(0.3 * SR):int(0.8 * SR)]))
    R['velocity_filter_none'] = lv; print('vel', lv)
    # stereo check: poly chord and unison
    h.init(); a = h.render([(0.05, 'on', n, 100) for n in (48, 55, 60, 64, 67)] + [(1.0, 'off', n) for n in (48, 55, 60, 64, 67)], 1.2)
    R['stereo_chord_LRdiff'] = float(np.abs(a[0] - a[1]).max())
    h.init(unison=1, detune=0.5); a = h.note(60, 100, 0.05, 1.0, 0.05); R['stereo_unison_LRdiff'] = float(np.abs(a[0] - a[1]).max())
    print('stereo', R['stereo_chord_LRdiff'], R['stereo_unison_LRdiff'])
    json.dump(R, open('out/voice/level.json', 'w'), indent=1)