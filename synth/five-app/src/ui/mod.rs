//! The panel.

pub mod keyboard;
pub mod widgets;

use crate::App;
use five_dsp::{P, Section};
use rune::{Cursor, Cx, El, TextStyle, Tx, col, el, oklch, row, text};
use widgets::{LABEL, pal, section};

fn button(key: &'static str, label: &'static str, f: fn(&mut App, &mut Tx)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .h(26.0)
        .px(11.0)
        .center()
        .radius(7.0)
        .fill(pal::cap())
        .border(1.0, pal::panel_edge())
        .cursor(Cursor::Pointer)
        .on_press_tx(f)
        .child(text(label).font(LABEL).color(pal::text()))
}

fn header(s: &App) -> El {
    let brand = row()
        .gap(10.0)
        .center_y()
        .child(
            text("FIVE")
                .font(TextStyle::new(20.0, 800.0).tracking(5.0))
                .color(pal::text()),
        )
        .child(
            text("polyphonic synthesizer")
                .font(TextStyle::new(11.0, 450.0))
                .color(pal::muted()),
        );
    let name = format!("{}{}", s.patch.name, if s.dirty { " •" } else { "" });
    let preset = row()
        .gap(4.0)
        .center_y()
        .child(button("preset/prev", "‹", |s, _| s.step_preset(-1)))
        .child(
            el().key("patch-name")
                .w(180.0)
                .h(26.0)
                .center()
                .radius(7.0)
                .fill(oklch(0.14, 0.012, 252.0))
                .border(1.0, pal::panel_edge())
                .child(
                    text(name)
                        .font(TextStyle::new(12.0, 600.0))
                        .color(oklch(0.84, 0.12, 75.0)),
                ),
        )
        .child(button("preset/next", "›", |s, _| s.step_preset(1)));
    let files = row()
        .gap(6.0)
        .child(button("init", "Init", |s, _| s.init_patch()))
        .child(button("open", "Open…", App::open_dialog))
        .child(button("save", "Save", App::save))
        .child(button("save-as", "Save As…", App::save_dialog));
    let meter_w = 90.0;
    let level = (1.0 + (s.meter.max(1e-5).log10() * 20.0) / 48.0).clamp(0.0, 1.0);
    let meter = el()
        .key("meter")
        .size(meter_w, 6.0)
        .radius(3.0)
        .fill(pal::track())
        .child(
            el().size(meter_w * level, 6.0)
                .radius(3.0)
                .fill(if s.meter > 0.9 {
                    oklch(0.68, 0.2, 25.0)
                } else {
                    oklch(0.76, 0.13, 150.0)
                }),
        );
    let status = col()
        .gap(5.0)
        .child(
            text(s.status.clone())
                .key("status")
                .font(TextStyle::new(10.5, 450.0))
                .color(pal::muted()),
        )
        .child(meter);
    row()
        .key("header")
        .w_full()
        .h(52.0)
        .px(18.0)
        .center_y()
        .justify_between()
        .child(brand)
        .child(row().gap(18.0).center_y().child(preset).child(files))
        .child(status)
}

fn panel(s: &App) -> El {
    use P::*;
    let top = row()
        .w_full()
        .gap(10.0)
        .child(section(
            s,
            Section::PolyMod,
            "Poly-Mod",
            &[PmodFenv, PmodOscB],
            &[&[PmodFreqA, PmodPwA], &[PmodFilter]],
        ))
        .child(section(
            s,
            Section::Lfo,
            "LFO",
            &[LfoFreq],
            &[&[LfoSaw], &[LfoTri], &[LfoSquare]],
        ))
        .child(section(
            s,
            Section::WheelMod,
            "Wheel-Mod",
            &[WmodMix, WmodAmount],
            &[&[WmodFreqA, WmodFreqB], &[WmodPwA, WmodPwB, WmodFilter]],
        ))
        .child(section(
            s,
            Section::OscA,
            "Osc A",
            &[OscAFreq, OscAPw],
            &[&[OscASaw, OscAPulse], &[OscASync]],
        ))
        .child(section(
            s,
            Section::OscB,
            "Osc B",
            &[OscBFreq, OscBFine, OscBPw],
            &[&[OscBSaw, OscBTri, OscBPulse], &[OscBLowFreq, OscBKbd]],
        ))
        .child(section(
            s,
            Section::Mixer,
            "Mixer",
            &[MixOscA, MixOscB, MixNoise],
            &[],
        ));
    let bottom = row()
        .w_full()
        .gap(10.0)
        .child(section(
            s,
            Section::Filter,
            "Filter",
            &[FilterCutoff, FilterRes, FilterEnvAmt, FilterVel],
            &[&[FilterKbd]],
        ))
        .child(section(
            s,
            Section::FilterEnv,
            "Filter Env",
            &[FenvAttack, FenvDecay, FenvSustain, FenvRelease],
            &[],
        ))
        .child(section(
            s,
            Section::AmpEnv,
            "Amp Env",
            &[AenvAttack, AenvDecay, AenvSustain, AenvRelease, AmpVel],
            &[],
        ))
        .child(section(
            s,
            Section::Voices,
            "Voices",
            &[Glide, UnisonDetune, Vintage],
            &[&[Unison, Release], &[VoiceCount], &[UnisonPriority]],
        ))
        .child(section(
            s,
            Section::Master,
            "Master",
            &[Tune, Volume],
            &[&[BendRange]],
        ));
    col().w_full().gap(10.0).child(top).child(bottom)
}

fn keys(s: &App) -> El {
    let oct = format!("Keys A–; · Z/X oct {:+}", s.octave);
    row()
        .key("keys")
        .w_full()
        .justify_between()
        .gap(14.0)
        .padding(12.0)
        .radius(12.0)
        .fill(pal::panel())
        .border(1.0, pal::panel_edge())
        .child(
            col().gap(8.0).child(keyboard::wheels(s)).child(
                text(oct)
                    .key("octave")
                    .font(TextStyle::new(9.0, 450.0))
                    .color(pal::muted()),
            ),
        )
        .child(keyboard::keyboard(s))
}

pub fn view(s: &App, _cx: &mut Cx<App>) -> El {
    col()
        .key("root")
        .w_full()
        .h_full()
        .fill(pal::bg())
        .child(header(s))
        .child(
            col()
                .key("body")
                .grow(1.0)
                .w_full()
                .items_center()
                .gap(12.0)
                .px(16.0)
                .pb(16.0)
                .child(panel(s))
                .child(keys(s)),
        )
}
