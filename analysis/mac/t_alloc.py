from five import *
h = Host()
def nf(n): return 440 * 2 ** ((n - 69) / 12)
def cents(f, r): return 1200 * np.log2(f / r)
VO = [9.77, -15.47, 4.89, -17.91, 5.70]
# baseline per note (disp 0)
base = {}
for n in (60, 62, 64, 66, 67, 69, 71, 72):
    h.init(); a = h.note(n, 100, 0.05, 0.6, 0.05); base[n] = cents(f0_precise(a[0, int(.2 * SR):int(.6 * SR)], guess=nf(n)), nf(n))
def ident(a, t0, t1, n):
    c = cents(f0_precise(a[0, int(t0 * SR):int(t1 * SR)], guess=nf(n)), nf(n)) - base[n]
    return int(np.argmin([abs(c - v) for v in VO])), round(c, 2)
seq = [60, 62, 64, 66, 67, 69, 71, 72, 60, 62, 60, 60, 64]
h.init(oscillators_pitch_dispersion=1.0)
ev = []; T = 0.5
for i, n in enumerate(seq): ev += [(0.05 + T * i, 'on', n, 100), (0.05 + T * i + 0.4, 'off', n)]
a = h.render(ev, 0.05 + T * len(seq) + 0.1)
print('sequential non-overlapping:', [(n, ident(a, 0.15 + T * i, 0.42 + T * i, n)) for i, n in enumerate(seq)])
# re-press held key
h.init(sawon1=0, vco_1_level=0, noise_level=1.0)
a = h.render([(0.05, 'on', 60, 100), (0.5, 'on', 60, 100), (1.0, 'off', 60), (1.5, 'off', 60)], 1.7)
e = env_rms(a[0], win=0.05)
print('re-press held key: rms before 0.45, after 0.8, after first off 1.2, after second off 1.6:', [round(float(e[int(t * SR)]), 4) for t in (0.45, 0.8, 1.2, 1.6)])
# steal: 5 held (A oldest), release C, new F
h.init(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_triangle=1, vca_release_s=0.95)
notes = [48, 52, 55, 59, 62]
ev = [(0.05 + 0.1 * i, 'on', n, 100) for i, n in enumerate(notes)] + [(0.8, 'off', 55), (1.0, 'on', 67, 100)] + [(2.6, 'off', n) for n in notes + [67]]
a = h.render(ev, 2.7); x = a[0, int(1.2 * SR):int(2.4 * SR)]
def amp(x, f):
    best = 0
    for c in np.linspace(-12, 12, 49):
        ff = f * 2 ** (c / 1200); t = np.arange(len(x)) / SR; w = np.hanning(len(x)); best = max(best, 2 * abs(np.sum(x * w * np.exp(-2j * np.pi * ff * t))) / np.sum(w))
    return round(best, 3)
print('steal with one releasing voice (55 released, 48 oldest):', {n: amp(x, nf(n)) for n in notes + [67]})
# steal: all 5 held, new note -> oldest? also after the oldest is re-pressed
ev = [(0.05 + 0.1 * i, 'on', n, 100) for i, n in enumerate(notes)] + [(1.0, 'on', 67, 100)] + [(2.6, 'off', n) for n in notes + [67]]
h.init(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_triangle=1); a = h.render(ev, 2.7); x = a[0, int(1.2 * SR):int(2.4 * SR)]
print('steal all held:', {n: amp(x, nf(n)) for n in notes + [67]})
# unison envelope retrigger on legato, with noise source
for leg in (0, 1):
    h.init(sawon1=0, vco_1_level=0, noise_level=1.0, unison=1, legato=leg, vca_attack_s=0.6, vca_decay_s=0.6, vca_sustain=0.3)
    a = h.render([(0.05, 'on', 48, 100), (2.5, 'on', 55, 100), (4.0, 'off', 55), (4.0, 'off', 48)], 4.2)
    e = env_rms(a[0], win=0.05)
    print('unison legato', leg, 'env at 2.4, 2.6, 2.8, 3.0, 3.8:', [round(float(e[int(t * SR)]), 4) for t in (2.4, 2.6, 2.8, 3.0, 3.8)])
for leg in (0, 1):
    h.init(sawon1=0, vco_1_level=0, noise_level=1.0, unison=0, legato=leg, vca_attack_s=0.6, vca_decay_s=0.6, vca_sustain=0.3)
    a = h.render([(0.05, 'on', 48, 100), (2.5, 'on', 55, 100), (2.52, 'off', 48), (4.0, 'off', 55)], 4.2)
    e = env_rms(a[0], win=0.05)
    print('poly legato', leg, 'env at 2.4, 2.6, 2.8, 3.0, 3.8:', [round(float(e[int(t * SR)]), 4) for t in (2.4, 2.6, 2.8, 3.0, 3.8)])
# unison level vs single
h.init(); a = h.note(60, 100, 0.05, 1, 0.05); s1 = rms(a[0, int(.3*SR):int(1*SR)])
h.init(sawon1=0, vco_1_level=0, noise_level=1.0); a = h.note(60, 100, 0.05, 1, 0.05); n1 = rms(a[0, int(.3*SR):int(1*SR)])
h.init(sawon1=0, vco_1_level=0, noise_level=1.0, unison=1); a = h.note(60, 100, 0.05, 1, 0.05); n5 = rms(a[0, int(.3*SR):int(1*SR)])
print('noise rms single', n1, 'unison', n5, 'ratio dB', 20*np.log10(n5/n1))