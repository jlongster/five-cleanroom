from five import *
import json
h = Host()
R = json.load(open('out/mod/poly.json')) if False else {}
rows = []
for amt in np.linspace(0, 0.3, 13):
    h.init(sawon1=0, vco_1_level=0, filter_frequency_hz=0.3, filter_resonance=1.0, filter_cutoff=1, filter_envelope=amt, vcf_sustain=1.0)
    a = h.note(60, 100, 0.05, 2.0, 0.05); x = a[0, int(1.0 * SR):int(2.0 * SR)]
    if rms(x) < 1e-3: rows.append(dict(knob=float(amt), f=None)); continue
    X = np.abs(np.fft.rfft(x * np.hanning(len(x)))); fr = np.fft.rfftfreq(len(x), 1 / SR)
    f = f0_precise(x, guess=fr[np.argmax(X[2:]) + 2])
    rows.append(dict(knob=float(amt), display=h.get('filter_envelope'), f=float(f), oct=float(np.log2(f / 53.146))))
    print(rows[-1])
json.dump(rows, open('out/mod/pm_env_filter_fine.json', 'w'), indent=1)
# also: does the main filter-env amount knob affect the poly-mod env depth? (filter_envelope_modulation=0 above). Check with it at 5:
h.init(freq_1=1, filter_envelope=0.2, vcf_sustain=1.0, filter_envelope_modulation=0.5); a = h.note(48, 100, 0.05, 1.0, 0.05)
print('pm env->A amt2 with main env amt5: f0', f0_precise(a[0, int(.3*SR):int(1.0*SR)], guess=130.8*2**(4/12)))
h.init(freq_1=1, filter_envelope=0.2, vcf_sustain=1.0, filter_envelope_modulation=0.0); a = h.note(48, 100, 0.05, 1.0, 0.05)
print('pm env->A amt2 with main env amt0: f0', f0_precise(a[0, int(.3*SR):int(1.0*SR)], guess=130.8*2**(4/12)))