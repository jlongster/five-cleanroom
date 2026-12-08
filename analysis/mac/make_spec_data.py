import json, numpy as np, csv, os
os.makedirs('spec_data', exist_ok=True)
M = json.load(open('param_maps.json'))
skip = ('select_', 'navigate', 'add_remove', 'clear_filters', 'active_filter', 'browse_back', 'sendvalues', 'previous_preset', 'next_preset', 'hw_controller', 'select_keylab',
        'oct_', 'saves_', 'undo_', 'redo_', 'all_', 'vst_', 'mpe_', 'hardware', 'fx')
with open('spec_data/param_display_tables.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['param_id', 'name', 'knob_0_to_1', 'display'])
    for k, v in M.items():
        if k.startswith(skip): continue
        tab = v['table']
        step = 1 if len(tab) <= 21 else 2
        for row in tab[::step]: w.writerow([k, v['name'], round(row[0], 4), row[1]])
# filter responses (dB vs fully-open path) at grid of frequencies
o = np.load('out/filt/open_ref.npz'); f = o['f']; Po = o['P']
grid = [20, 30, 50, 70, 100, 150, 200, 300, 500, 700, 1000, 1500, 2000, 3000, 4000, 5000, 6000, 8000, 10000, 12000, 15000, 18000, 20000]
d = np.load('out/filt/cutoff_sweep.npz')
def sm(P, q):  # average PSD in +-1/12 octave
    m = (f > q * 2 ** (-1 / 12)) & (f < q * 2 ** (1 / 12)); return float(np.mean(P[m])) if m.sum() else float(np.interp(q, f, P))
with open('spec_data/filter_response_res0.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['cutoff_knob', 'display_hz'] + [f'{g}Hz' for g in grid])
    for i, kn in enumerate(d['knobs']):
        w.writerow([round(float(kn), 3), round(6.9 * 900 ** float(kn), 1)] + [round(10 * np.log10(sm(d['P'][i], g) / sm(Po, g)), 1) for g in grid])
rs = np.load('out/filt/res_sweep.npz')
with open('spec_data/filter_response_resonance.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['cutoff_knob', 'res_knob', 'res_display'] + [f'{g}Hz' for g in grid])
    for ck in rs['ck']:
        for j, rk in enumerate(rs['rk']):
            w.writerow([float(ck), round(float(rk), 3), round(float(rk) * 10, 2)] + [round(10 * np.log10(sm(rs[f'P_{ck}'][j], g) / sm(Po, g)), 1) for g in grid])
fits = json.load(open('out/filt/fits.json'))
with open('spec_data/filter_fit_res0.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['cutoff_knob', 'display_hz', 'fitted_fc_hz', 'fitted_k', 'fitted_gain_db', 'fit_rms_err_db'])
    for r in fits['cutoff_res0']: w.writerow([round(r['knob'], 3), round(r['disp'], 1), round(r['fc'], 1), round(r['k'], 3), round(r['g_db'], 2), round(r['err_db'], 2)])
with open('spec_data/filter_fit_resonance.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['cutoff_knob', 'res_knob', 'fitted_fc_hz', 'fitted_k', 'fitted_gain_db', 'peak_hz', 'peak_db', 'passband_db'])
    for r in fits['res']: w.writerow([r['cut_knob'], round(r['res_knob'], 3), round(r['fc'], 1), round(r['k'], 3), round(r['g_db'], 2), round(r['peak_f'], 1), round(r['peak_db'], 2), None if r['passband_db'] is None else round(r['passband_db'], 2)])
so = json.load(open('out/filt/selfosc.json'))
with open('spec_data/filter_selfosc.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['cutoff_knob', 'display_hz', 'selfosc_hz', 'rms', 'peak', 'h2_db', 'h3_db'])
    for r in so['selfosc_vs_cutoff']: w.writerow([round(r['knob'], 3), r['display'], round(r['f'], 3), round(r['rms'], 4), round(r['peak'], 4), round(r['h2'], 1), round(r['h3'], 1)])
o1 = json.load(open('out/osc/osc1.json')); o2 = json.load(open('out/osc/osc2.json'))
with open('spec_data/osc_keytrack.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['note', 'nominal_hz', 'measured_hz', 'cents_error'])
    seen = set()
    for r in sorted([r for r in o1['keytrack_A'] if r['rep'] == 0] + o2['keytrack_high'], key=lambda r: r['note']):
        if r['note'] in seen: continue
        seen.add(r['note']); w.writerow([r['note'], round(440 * 2 ** ((r['note'] - 69) / 12), 3), round(r['f0'], 3), round(r['cents'], 2)])
W = json.load(open('out/osc/folded_waves.json'))
with open('spec_data/osc_single_cycles.csv', 'w', newline='') as fh:
    keys = [k for k in W if k.endswith('@36') or k.endswith('@60')]
    w = csv.writer(fh); w.writerow(['phase'] + keys)
    for i in range(0, 512, 4): w.writerow([round(i / 512, 4)] + [round(W[k][i], 4) for k in keys])
with open('spec_data/osc_harmonics.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['wave@note', 'f0'] + [f'h{k}_db' for k in range(1, 41)])
    for k, v in o1['waves'].items():
        if v.get('silent'): continue
        w.writerow([k, round(v['f0'], 3)] + v['harm_db'][:40])
ef = json.load(open('out/env/amp_fits.json')); M2 = M
def disp(par, x):
    tab = M2[par]['table']; xs = [t[0] for t in tab]; i = int(np.argmin(np.abs(np.array(xs) - x))); return tab[i][1]
with open('spec_data/env_fits.csv', 'w', newline='') as fh:
    w = csv.writer(fh); w.writerow(['segment', 'knob', 'display_s', 'fit'])
    for r in ef['attack']: w.writerow(['attack', r['knob'], disp('vca_attack_s', r['knob']), f"L={r['L']:.4f} tau={r['tau']:.6g} t_end={r['t_end']:.6g}"])
    for seg in ('decay', 'release'):
        for r in ef[seg]: w.writerow([seg, r['knob'], disp(f'vca_{seg}_s', r['knob']), f"lambda={r['lam']:.6g} b={r['b']:.5f}"])
print(os.listdir('spec_data'))