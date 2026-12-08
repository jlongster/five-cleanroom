"""Black-box host helpers for measuring the reference plugin (audio output only)."""
import pedalboard, numpy as np, json, os
from mido import Message
from scipy import signal

SR = 48000
PLUG = "/Library/Audio/Plug-Ins/VST3/Prophet-5 V.vst3"
HERE = os.path.dirname(os.path.abspath(__file__))

# Init patch, in normalized (0..1) host parameter values.
INIT = dict(
    vco_1_frequency_semitones=0.4, vco_1_pulse_width=0.4948979616, sawon1=1, vco_1_square=0, vco_1_sync=0,
    vco_2_frequency_semitones=0.4, vco_2_fine_tune_cents=0.5, vco_2_pulse_width=0.4948979616,
    vco_2_saw=0, vco_2_triangle=0, vco_2_square=0, vco_2_lfo_mode=0, vco_2_key_follow=1,
    osc_2=0, filter_envelope=0, freq_1=0, pulse_width_1=0, filter_cutoff=0,
    vco_1_level=1, vco_2_level=0, noise_level=0,
    mw_lfo_vco_1_pulse_width_modulation=0, mw_lfo_vco_2_pulse_width_modulation=0,
    mw_lfo_vco_1_frequency_modulation=0, mw_lfo_vco_2_frequency_modulation=0,
    filter_frequency_hz=1.0, filter_resonance=0, filter_key_follow=0, filter_lfo_modulation=0,
    filter_envelope_modulation=0,
    vcf_attack_s=0, vcf_decay_s=0, vcf_sustain=1, vcf_release_s=0,
    vca_attack_s=0, vca_decay_s=0, vca_sustain=1, vca_release_s=0,
    lfo_rate_type=0, lfo_rate_unsynced_hz=0.5, lfo_ramp=0, lfo_triangle=1, lfo_square=0,
    lfo_modwheel_modulation_source=0,
    arp_on_off=0, unison=0, legato=0, glide_s=0, pitch_bend=0.5, pitch_bend_range_semitones=1/11,
    mod_wheel=0, chord_mode_on_off=0, hold=0, aftertouch=0, master_tune_hz=0.5,
    oscillators_pitch_dispersion=0, oscillators_pulse_width_dispersion=0, filter_cutoff_dispersion=0,
    filter_resonance_dispersion=0, envelope_times_dispersion=0, modulations_dispersion=0, level_dispersion=0,
    master_volume_db=1.0,
    fx1_dry_wet=0, fx2_dry_wet=0, fx3_dry_wet=0, fx1_bypass=1, fx2_bypass=1, fx3_bypass=1,
)
for k in ['lfo2_dest_1_amount','lfo2_dest_2_amount','function_dest_1_amount','function_dest_2_amount',
          'velocity_dest_1_amount','velocity_dest_2_amount','velocity_dest_3_amount',
          'aftertouch_dest_1_amount','aftertouch_dest_2_amount','aftertouch_dest_3_amount',
          'modwheel_dest_1_amount','modwheel_dest_2_amount','modwheel_dest_3_amount',
          'keyboard_tracking_dest_1_amount','keyboard_tracking_dest_2_amount','keyboard_tracking_dest_3_amount',
          'mpe_slide_dest_1_amount','mpe_slide_dest_2_amount']:
    INIT[k] = 0.5

class Host:
    def __init__(self):
        self.p = pedalboard.load_plugin(PLUG)
        self.p([Message('note_on', note=60, velocity=1, time=0.0)], duration=0.05, sample_rate=SR, num_channels=2)
        self.factory = {k: v.raw_value for k, v in self.p.parameters.items()}
        self.maps = json.load(open(os.path.join(HERE, 'param_maps.json')))

    def set(self, **kv):
        for k, v in kv.items():
            self.p.parameters[k].raw_value = float(v)

    def get(self, k):
        return self.p.parameters[k].string_value

    def init(self, **kv):
        self.set(**INIT)
        self.set(**kv)

    def disp(self, k, x):
        """Displayed string for normalized value x (no side effects kept)."""
        v = self.p.parameters[k]; o = v.raw_value; v.raw_value = float(x); s = v.string_value; v.raw_value = o
        return s

    def render(self, events, dur, settle=0.3, sr=SR):
        """events: list of (time_s, kind, *args); kinds: on(note,vel) off(note) cc(num,val) bend(val -8192..8191) at(val)"""
        msgs = []
        for e in events:
            t, kind = e[0], e[1]
            if kind == 'on': msgs.append(Message('note_on', note=e[2], velocity=e[3] if len(e) > 3 else 100, time=t))
            elif kind == 'off': msgs.append(Message('note_off', note=e[2], velocity=0, time=t))
            elif kind == 'cc': msgs.append(Message('control_change', control=e[2], value=e[3], time=t))
            elif kind == 'bend': msgs.append(Message('pitchwheel', pitch=e[2], time=t))
            elif kind == 'at': msgs.append(Message('aftertouch', value=e[2], time=t))
        msgs.sort(key=lambda m: m.time)
        # NOTE: reset=True makes the plugin revert to its stored state (drops host parameter edits),
        # so we never reset; instead we kill sound with CC120/123 and let parameters settle.
        if settle:
            kill = [Message('control_change', control=123, value=0, time=0.0), Message('control_change', control=120, value=0, time=0.0)]
            z = self.p.process(kill, duration=settle, sample_rate=sr, num_channels=2, buffer_size=256, reset=False)
            self.last_settle_tail = float(np.abs(np.asarray(z)[:, -256:]).max())
        a = self.p.process(msgs, duration=dur, sample_rate=sr, num_channels=2, buffer_size=256, reset=False)
        return np.asarray(a, dtype=np.float64)

    def note(self, note=60, vel=100, on=0.05, length=1.0, tail=0.3, sr=SR):
        return self.render([(on, 'on', note, vel), (on + length, 'off', note)], on + length + tail, sr=sr)

# ---------------- analysis helpers ----------------
def mono(a): return a.mean(axis=0) if a.ndim == 2 else a

def f0_est(x, sr=SR, fmin=5, fmax=12000, guess=None):
    """Fundamental via FFT peak + parabolic interp, refined with autocorrelation-free phase method."""
    x = x - x.mean()
    n = len(x); w = np.hanning(n); X = np.abs(np.fft.rfft(x * w, n * 4)); f = np.fft.rfftfreq(n * 4, 1 / sr)
    m = (f > fmin) & (f < fmax)
    if guess:
        m &= (f > guess / 1.5) & (f < guess * 1.5)
    i = np.argmax(np.where(m, X, 0))
    a, b, c = np.log(X[i - 1] + 1e-30), np.log(X[i] + 1e-30), np.log(X[i + 1] + 1e-30)
    d = 0.5 * (a - c) / (a - 2 * b + c)
    return (i + d) * sr / (n * 4)

def f0_zc(x, sr=SR):
    """Fundamental by linear-interpolated positive-going zero crossings (for clean periodic signals)."""
    x = x - x.mean()
    s = np.where((x[:-1] < 0) & (x[1:] >= 0))[0]
    t = s + (-x[s]) / (x[s + 1] - x[s])
    if len(t) < 3: return np.nan
    p = np.diff(t)
    return sr / np.median(p)

def f0_precise(x, sr=SR, guess=None):
    """Fit sinusoid frequency by maximizing DTFT magnitude around guess (golden section)."""
    x = x - x.mean(); n = len(x); t = np.arange(n) / sr; w = np.hanning(n)
    g = f0_est(x, sr, guess=guess)  # coarse FFT peak (within guess/1.5..guess*1.5 if guess given)
    def mag(f): return -np.abs(np.sum(x * w * np.exp(-2j * np.pi * f * t)))
    from scipy.optimize import minimize_scalar
    bw = 0.5 * sr / n  # coarse estimate is good to a fraction of a bin
    r = minimize_scalar(mag, bounds=(g - bw, g + bw), method='bounded', options=dict(xatol=1e-7))
    return r.x

def harmonics(x, f0, sr=SR, n=40):
    """Complex amplitudes of harmonics k*f0 (k=1..n) by least squares projection over whole segment."""
    x = x - 0; N = len(x); t = np.arange(N) / sr; w = np.hanning(N); out = []
    for k in range(1, n + 1):
        fk = k * f0
        if fk > sr / 2: out.append(0); continue
        out.append(2 * np.sum(x * w * np.exp(-2j * np.pi * fk * t)) / np.sum(w))
    return np.array(out)

def rms(x): return float(np.sqrt(np.mean(np.square(x))))
def db(x): return 20 * np.log10(np.maximum(np.abs(x), 1e-12))

def env_rms(x, sr=SR, win=0.002):
    n = max(1, int(win * sr)); k = np.ones(n) / n
    return np.sqrt(np.convolve(x * x, k, mode='same'))

def psd(x, sr=SR, nper=8192):
    f, P = signal.welch(x, sr, nperseg=nper, window='hann')
    return f, P