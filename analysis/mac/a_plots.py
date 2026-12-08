import json, numpy as np, os, csv
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
P = 'out/plots'; F = {}
o1 = json.load(open('out/osc/osc1.json')); o2 = json.load(open('out/osc/osc2.json')); o3 = json.load(open('out/osc/osc3.json'))
# keytrack
kt = [(r['note'], r['cents']) for r in o1['keytrack_A'] if r['rep'] == 0]
kt += [(r['note'], r['cents']) for r in o2['keytrack_high'] if r['note'] not in [k for k, _ in kt]]
kt = sorted(kt); n = np.array([k for k, _ in kt]); c = np.array([v for _, v in kt])
m = n <= 112; co = np.polyfit((n[m] - 60) / 12, c[m], 5); F['keytrack_poly5_x=(note-60)/12'] = co.tolist()
res = c[m] - np.polyval(co, (n[m] - 60) / 12); F['keytrack_fit_rms_cents'] = float(np.sqrt(np.mean(res ** 2)))
plt.figure(figsize=(9, 4)); plt.plot(n, c, 'o-', label='measured (osc A, voice 1, dispersion 0)'); xx = np.linspace(12, 112, 200); plt.plot(xx, np.polyval(co, (xx - 60) / 12), '--', label='poly fit')
plt.xlabel('MIDI note'); plt.ylabel('cents vs 12-TET (A4=440)'); plt.grid(alpha=.3); plt.legend(); plt.title('Oscillator pitch-tracking error'); plt.savefig(f'{P}/osc_keytrack_cents.png', dpi=90); plt.close()
F['keytrack_table'] = kt
# PW duty
for osc in ('A',):
    rows = o1['pw'][osc]; kn = [r['knob'] for r in rows if r.get('duty') is not None]; du = [r['duty'] for r in rows if r.get('duty') is not None]
    disp = [float(r['display']) for r in rows if r.get('duty') is not None]
    F['pw_duty_fit'] = np.polyfit(disp, du, 1).tolist()
    plt.figure(figsize=(6, 4)); plt.plot(disp, du, 'o'); plt.xlabel('Pulse Width display (%)'); plt.ylabel('fraction of period HIGH'); plt.grid(alpha=.3); plt.title('Pulse width: display vs measured duty')
    plt.savefig(f'{P}/osc_pw_duty.png', dpi=90); plt.close()
# saw open-path harmonics
d = np.load('out/filt/saw_open.npz'); H = d['H']; f0 = float(d['f0']); k = np.arange(1, len(H) + 1)
rel = 20 * np.log10(np.abs(H)) - 20 * np.log10(1 / k); rel -= np.mean(rel[(k * f0 > 150) & (k * f0 < 300)])
F['saw_open_path_db'] = [(round(float(k[i] * f0), 1), round(float(rel[i]), 2)) for i in range(0, len(k), 5)]
on = np.load('out/filt/open_ref.npz'); fo, Po = on['f'], on['P']; refo = np.mean(Po[(fo > 150) & (fo < 300)])
plt.figure(figsize=(9, 4)); plt.semilogx(k * f0, rel, '.', label='saw harmonics / ideal 1/n (osc path, filter fully open)')
plt.semilogx(fo[1:], 10 * np.log10(Po[1:] / refo), label='noise PSD (filter fully open)'); plt.xlim(10, 24000); plt.ylim(-20, 3); plt.grid(alpha=.3, which='both'); plt.legend(); plt.xlabel('Hz'); plt.ylabel('dB')
plt.title('Fixed path response with VCF fully open'); plt.savefig(f'{P}/path_open_response.png', dpi=90); plt.close()
F['noise_open_db'] = [(q, round(float(10 * np.log10(np.interp(q, fo, Po) / refo)), 2)) for q in (20, 50, 100, 1000, 3000, 5000, 8000, 10000, 12000, 15000, 18000, 20000, 22000)]
F['saw_open_db_at'] = [(q, round(float(np.interp(q, k * f0, rel)), 2)) for q in (100, 1000, 3000, 5000, 8000, 10000, 12000, 15000, 18000, 20000, 22000)]
# filter cutoff
so = json.load(open('out/filt/selfosc.json')); fits = json.load(open('out/filt/fits.json'))
kn = np.array([r['knob'] for r in so['selfosc_vs_cutoff']]); fs = np.array([r['f'] for r in so['selfosc_vs_cutoff']])
F['cutoff_selfosc_fit_log2'] = np.polyfit(kn, np.log2(fs), 1).tolist()
fc_fit = [(r['knob'], r['fc']) for r in fits['cutoff_res0'] if r['knob'] >= 0.3]
plt.figure(figsize=(8, 4.5)); plt.semilogy(kn, fs, 'o', label='self-oscillation freq (res 10)'); plt.semilogy([a for a, _ in fc_fit], [b for _, b in fc_fit], 'x', label='ladder-model fc fitted to noise response (res 0)')
plt.semilogy(kn, 6.9 * 900 ** kn, '-', label='6.9 * 900^knob'); plt.xlabel('Cutoff knob (normalized 0..1)'); plt.ylabel('Hz'); plt.grid(alpha=.3, which='both'); plt.legend(); plt.title('VCF cutoff vs knob (key follow off)')
plt.savefig(f'{P}/filter_cutoff_curve.png', dpi=90); plt.close()
# filter responses family
dd = np.load('out/filt/cutoff_sweep.npz'); f = dd['f']; Pc = dd['P']
def lad(ff, fc, kk): s = 1j * ff / fc; return 1 / ((1 + s) ** 4 + kk)
plt.figure(figsize=(10, 5))
for i in range(8, 41, 4):
    r = 10 * np.log10(Pc[i] / Po); plt.semilogx(f[1:], r[1:], lw=1)
    plt.semilogx(f[1:], 20 * np.log10(np.abs(lad(f[1:], 6.9 * 900 ** dd['knobs'][i], 0))), 'k:', lw=.8)
plt.ylim(-100, 5); plt.xlim(20, 22000); plt.grid(alpha=.3, which='both'); plt.xlabel('Hz'); plt.ylabel('dB'); plt.title('VCF response, resonance 0, knob 0.2..1.0 (colour: measured; dotted: ideal 4-pole at 6.9*900^knob)')
plt.savefig(f'{P}/filter_response_res0.png', dpi=90); plt.close()
rs = np.load('out/filt/res_sweep.npz')
plt.figure(figsize=(10, 5))
for j in range(0, 15, 2):
    r = 10 * np.log10(rs['P_0.7'][j] / Po); plt.semilogx(f[1:], r[1:], lw=1, label=f'res {rs["rk"][j]*10:.1f}')
plt.ylim(-60, 30); plt.xlim(20, 22000); plt.grid(alpha=.3, which='both'); plt.legend(fontsize=8); plt.xlabel('Hz'); plt.ylabel('dB'); plt.title('VCF response vs resonance, cutoff knob 0.7 (~807 Hz)')
plt.savefig(f'{P}/filter_response_resonance.png', dpi=90); plt.close()
# k vs res knob
rr = [r for r in fits['res'] if r['cut_knob'] in (0.55, 0.7)]
kk = {}
for r in rr: kk.setdefault(round(r['res_knob'], 3), []).append(r['k'])
xs = np.array(sorted(kk)); ys = np.array([np.mean(kk[x]) for x in xs])
m = xs <= 0.651; F['k_vs_res_knob_table'] = [(float(a), round(float(b), 3)) for a, b in zip(xs, ys)]
co = np.polyfit(xs[m], ys[m], 3); F['k_poly3_vs_resknob(<=0.65)'] = co.tolist()
plt.figure(figsize=(6, 4)); plt.plot(xs * 10, ys, 'o', label='fitted feedback k'); xx = np.linspace(0, 0.68, 50); plt.plot(xx * 10, np.polyval(co, xx), '--'); plt.axhline(4, color='r', lw=.8)
plt.xlabel('Resonance display (0..10)'); plt.ylabel('ladder feedback k'); plt.grid(alpha=.3); plt.title('Resonance knob -> feedback (self-osc at k=4)'); plt.savefig(f'{P}/filter_k_vs_res.png', dpi=90); plt.close()
thr = so['threshold_noinput']
plt.figure(figsize=(6, 4)); plt.plot([float(r['display']) for r in thr], [r['rms'] for r in thr], 'o-'); plt.xlabel('Resonance display'); plt.ylabel('self-osc output RMS'); plt.grid(alpha=.3); plt.title('Self-oscillation amplitude vs resonance (cutoff 807 Hz)')
plt.savefig(f'{P}/filter_selfosc_amp.png', dpi=90); plt.close()
# envelopes
ef = json.load(open('out/env/amp_fits.json'))
L = 2.3106; b = 0.84842; t = np.linspace(0, 1.2, 500)
plt.figure(figsize=(10, 4)); plt.subplot(1, 2, 1)
tau = 1 / -np.log(1 - 1 / L); plt.plot(t, np.clip(L * (1 - np.exp(-t / tau)), 0, 1)); plt.plot(t, np.clip(t, 0, 1), ':'); plt.title('Attack shape (t / T_display)'); plt.grid(alpha=.3)
plt.subplot(1, 2, 2); tt = np.linspace(0, 1.3, 500); lam = 8.46
e = 1 / (b + (1 - b) * np.exp(lam * tt)); plt.plot(tt, 20 * np.log10(e)); plt.plot(tt, -57.1 * tt, ':'); plt.ylim(-90, 1); plt.title('Decay/Release shape, dB vs t / T_display'); plt.grid(alpha=.3)
plt.savefig(f'{P}/env_shapes.png', dpi=90); plt.close()
TR = json.load(open('out/env/amp_release_traces.json')); plt.figure(figsize=(8, 4))
for k_ in ('0.50', '0.60', '0.70', '0.80'):
    v = TR[k_]; tt = np.array(v['t']); e = np.array(v['e']); plt.plot(tt, 20 * np.log10(np.maximum(e, 1e-6)), label=f'knob {k_}')
plt.xlim(-0.05, 4); plt.ylim(-90, 3); plt.legend(); plt.grid(alpha=.3); plt.xlabel('s after note-off'); plt.ylabel('dB'); plt.title('Measured amp release'); plt.savefig(f'{P}/env_release_measured.png', dpi=90); plt.close()
json.dump(F, open('out/fits_summary.json', 'w'), indent=1)
print(json.dumps({k: v for k, v in F.items() if 'table' not in k and 'open' not in k}, indent=0))