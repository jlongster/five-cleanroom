from five import *
import json
from scipy.signal import hilbert, butter, sosfiltfilt
from scipy.optimize import least_squares
h = Host()
CAR = dict(sawon1=0, vco_1_level=0, vco_2_level=1, vco_2_triangle=1); NOTE = 108
def amp_env(a):
    sos = butter(4, [2500, 6000], 'bandpass', fs=SR, output='sos'); return np.abs(hilbert(sosfiltfilt(sos, a[0])))
h.init(**CAR); ref = np.median(amp_env(h.note(NOTE, 100, 0.1, 1.0, 0.1))[int(.5*SR):int(1.0*SR)])
R = {}
b = 0.84842
def ode_release(e0, lam, t):  # de/dt = -lam e (1 - b e)
    return 1 / (b + (1 / e0 - b) * np.exp(lam * t))
# release from sustain S
for S in (0.3, 0.6):
    h.init(**CAR, vca_sustain=S, vca_decay_s=0.0, vca_release_s=0.7); lam = 8.46 / float(h.get('vca_release_s'))
    a = h.note(NOTE, 100, 0.1, 0.6, 3.0); e = amp_env(a) / ref; t = np.arange(len(e)) / SR - 0.7
    m = (t > 0.001) & (e > 1e-3)
    pred_ode = ode_release(S, lam, t[m]); pred_scaled = S * ode_release(1.0, lam, t[m])
    R[f'release_from_{S}'] = dict(err_ode_db=float(np.sqrt(np.mean((db(pred_ode) - db(e[m])) ** 2))), err_scaled_db=float(np.sqrt(np.mean((db(pred_scaled) - db(e[m])) ** 2))))
    # free fit of lam with scaled and ode
    print(S, R[f'release_from_{S}'])
# decay toward sustain S
for S in (0.3, 0.6):
    h.init(**CAR, vca_sustain=S, vca_decay_s=0.7); lam = 8.46 / float(h.get('vca_decay_s'))
    a = h.note(NOTE, 100, 0.1, 4.0, 0.05); e = amp_env(a) / ref; t = np.arange(len(e)) / SR - 0.1
    m = (t > 0.004) & (t < 3.5)
    y = e[m] - S; tt = t[m]
    cand = {'S+(1-S)*g': S + (1 - S) * ode_release(1.0, lam, tt)}
    for k, v in cand.items():
        R[f'decay_to_{S}_{k}'] = float(np.sqrt(np.mean((v - e[m]) ** 2)))
    # fit lam, b2 free: e = S + (1-S)/(b2+(1-b2)exp(lam t))
    f = lambda p: S + (1 - S) / (p[1] + (1 - p[1]) * np.exp(p[0] * (tt - p[2]))) - e[m]
    r = least_squares(f, [lam, b, 0.002], bounds=([0, 0, -0.01], [1e4, 0.999, 0.05]))
    R[f'decay_to_{S}_fit'] = dict(lam=float(r.x[0]), b=float(r.x[1]), t0=float(r.x[2]), lam_nominal=lam, err=float(np.sqrt(np.mean(r.fun ** 2))))
    print(S, R[f'decay_to_{S}_{k}'], R[f'decay_to_{S}_fit'])
# attack retrigger from release
h.init(**CAR, vca_attack_s=0.6, vca_decay_s=0.0, vca_sustain=1, vca_release_s=0.7)
a = h.render([(0.1, 'on', NOTE, 100), (2.0, 'off', NOTE), (2.3, 'on', NOTE, 100), (5.0, 'off', NOTE)], 5.5)
e = amp_env(a) / ref; t = np.arange(len(e)) / SR
R['retrig'] = dict(level_at_retrig=float(e[int(2.3 * SR)]), min_after=float(e[int(2.3 * SR):int(2.35 * SR)].min()),
                   t_to_0_99=float(t[int(2.3 * SR) + np.argmax(e[int(2.3 * SR):] > 0.99)] - 2.3), trace=[float(v) for v in e[int(2.25 * SR):int(3.6 * SR):240]])
print('retrig', {k: v for k, v in R['retrig'].items() if k != 'trace'})
# same with legato=1 overlapping notes
for leg in (0, 1):
    h.init(**CAR, vca_attack_s=0.6, vca_decay_s=0.6, vca_sustain=0.3, legato=leg, unison=0)
    a = h.render([(0.1, 'on', NOTE, 100), (1.5, 'on', NOTE - 12, 100), (1.6, 'off', NOTE), (3.0, 'off', NOTE - 12)], 3.3)
    sos = butter(4, [1000, 6000], 'bandpass', fs=SR, output='sos'); e = np.abs(hilbert(sosfiltfilt(sos, a[0]))) / ref
    R[f'overlap_leg{leg}'] = [float(v) for v in e[int(1.3 * SR):int(2.5 * SR):480]]
    print('leg', leg, np.round(R[f'overlap_leg{leg}'][::5], 3))
json.dump(R, open('out/env/amp_extra.json', 'w'), indent=1)