//! Panel controls: knobs, switches, choices and section cards, in Five's own look.

use crate::App;
use crate::display;
use five_dsp::{Kind, P, Section};
use rune::{
    Color, Cursor, Drag, El, LineCap, Phase, Shape, TextStyle, Tx, col, el, oklch, row, text,
};

pub mod pal {
    use rune::{Color, oklch};
    pub fn bg() -> Color {
        oklch(0.165, 0.014, 252.0)
    }
    pub fn panel() -> Color {
        oklch(0.212, 0.016, 252.0)
    }
    pub fn panel_edge() -> Color {
        oklch(0.27, 0.016, 252.0)
    }
    pub fn text() -> Color {
        oklch(0.93, 0.012, 85.0)
    }
    pub fn muted() -> Color {
        oklch(0.64, 0.018, 252.0)
    }
    pub fn track() -> Color {
        oklch(0.31, 0.014, 252.0)
    }
    pub fn cap() -> Color {
        oklch(0.285, 0.012, 252.0)
    }
    pub fn cap_top() -> Color {
        oklch(0.35, 0.012, 252.0)
    }
    pub fn shadow() -> Color {
        rune::oklcha(0.0, 0.0, 0.0, 0.45)
    }
}

/// Each section's accent.
pub fn accent(s: Section) -> Color {
    let hue = match s {
        Section::PolyMod => 355.0,
        Section::Lfo | Section::WheelMod => 150.0,
        Section::OscA | Section::OscB => 205.0,
        Section::Mixer => 95.0,
        Section::Filter => 48.0,
        Section::FilterEnv | Section::AmpEnv => 300.0,
        Section::Voices => 255.0,
        Section::Master => 75.0,
    };
    oklch(0.76, 0.13, hue)
}

pub const LABEL: TextStyle = TextStyle::new(10.5, 520.0);
pub const VALUE: TextStyle = TextStyle::new(10.5, 450.0);
pub const TITLE: TextStyle = TextStyle::new(10.5, 680.0).tracking(1.2);

const KNOB: f32 = 44.0;
const CELL: f32 = 62.0;
const SWEEP: f32 = 135.0f32 * std::f32::consts::PI / 180.0;

fn arc(c: f32, r: f32, a0: f32, a1: f32) -> Vec<[f32; 2]> {
    let n = ((a1 - a0).abs() / 0.08).ceil().max(1.0) as usize;
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            [c + r * a.sin(), c - r * a.cos()]
        })
        .collect()
}

fn knob_ring(v: f32, bipolar: bool, color: Color) -> Shape {
    let c = KNOB / 2.0;
    let r = c - 2.5;
    let at = |t: f32| -SWEEP + 2.0 * SWEEP * t;
    let from = if bipolar { 0.0 } else { -SWEEP };
    let mut s = Shape::new().stroke_with(
        arc(c, r, -SWEEP, SWEEP),
        false,
        3.0,
        LineCap::Round,
        pal::track(),
    );
    if (at(v) - from).abs() > 0.01 {
        s = s.stroke_with(arc(c, r, from, at(v)), false, 3.0, LineCap::Round, color);
    }
    s
}

fn pointer(v: f32, d: f32) -> Shape {
    let a = -SWEEP + 2.0 * SWEEP * v;
    let c = d / 2.0;
    let (s, co) = (a.sin(), a.cos());
    Shape::new().line(
        [c + s * c * 0.3, c - co * c * 0.3],
        [c + s * c * 0.78, c - co * c * 0.78],
        2.2,
        LineCap::Round,
        pal::text(),
    )
}

pub fn knob(s: &App, p: P) -> El {
    let info = p.info();
    let v = s.patch.params.get(p);
    let acc = accent(info.section);
    let cap_d = KNOB - 13.0;
    let cap = el()
        .size(cap_d, cap_d)
        .absolute(6.5, 6.5)
        .radius(cap_d / 2.0)
        .gradient(pal::cap_top(), pal::cap())
        .shadow(1.5, 4.0, pal::shadow())
        .shape(pointer(v, cap_d));
    let dial = el()
        .key(info.id)
        .role("slider")
        .label(info.name)
        .a11y_value(display::value(p, v))
        .size(KNOB, KNOB)
        .cursor(Cursor::Pointer)
        .shape(knob_ring(v, info.kind == Kind::Bipolar, acc))
        .on_drag(
            move |s: &mut App, d: &mut Drag, tx: &mut Tx| match d.phase {
                Phase::Down => d.data = s.patch.params.get(p),
                Phase::Move => {
                    s.set_param(p, d.data - d.dy / 180.0);
                    tx.instant();
                }
                Phase::Up => {
                    if d.cancelled() {
                        s.set_param(p, d.data);
                    }
                }
            },
        )
        .on_double_press(move |s: &mut App| s.set_param(p, p.info().default))
        .on_wheel(move |s: &mut App, e, tx: &mut Tx| {
            let v = s.patch.params.get(p);
            s.set_param(p, v - e.dy * 0.002);
            tx.instant();
            true
        })
        .child(cap);
    col()
        .w(CELL)
        .items_center()
        .gap(3.0)
        .child(dial)
        .child(text(info.name).font(LABEL).color(pal::muted()))
        .child(
            text(display::value(p, v))
                .key(format!("{}/value", info.id))
                .font(VALUE)
                .color(pal::text()),
        )
}

pub fn switch(s: &App, p: P) -> El {
    let info = p.info();
    let on = s.patch.params.on(p);
    let acc = accent(info.section);
    let led = el()
        .size(7.0, 7.0)
        .radius(3.5)
        .fill(if on { acc } else { pal::track() })
        .shadow(
            0.0,
            if on { 6.0 } else { 0.0 },
            if on {
                acc.alpha(0.7)
            } else {
                Color::TRANSPARENT
            },
        );
    row()
        .key(info.id)
        .role("switch")
        .label(info.name)
        .checked(on)
        .h(22.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .radius(11.0)
        .fill(if on { acc.alpha(0.14) } else { pal::cap() })
        .border(
            1.0,
            if on {
                acc.alpha(0.55)
            } else {
                pal::panel_edge()
            },
        )
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App| {
            let v = if s.patch.params.on(p) { 0.0 } else { 1.0 };
            s.set_param(p, v);
        })
        .child(led)
        .child(
            text(info.name)
                .font(LABEL)
                .color(if on { pal::text() } else { pal::muted() }),
        )
}

pub fn choice(s: &App, p: P) -> El {
    let info = p.info();
    let Kind::Choice(labels) = info.kind else {
        return el();
    };
    let cur = s.patch.params.index(p);
    let acc = accent(info.section);
    let mut segs = row()
        .key(info.id)
        .role("radiogroup")
        .label(info.name)
        .h(22.0)
        .radius(6.0)
        .fill(pal::cap())
        .border(1.0, pal::panel_edge())
        .padding(2.0)
        .gap(2.0);
    for (i, l) in labels.iter().enumerate() {
        let on = i == cur;
        segs = segs.child(
            el().key(format!("{}/{i}", info.id))
                .role("radio")
                .label(*l)
                .checked(on)
                .h_full()
                .px(6.0)
                .center()
                .radius(4.0)
                .fill(if on {
                    acc.alpha(0.22)
                } else {
                    Color::TRANSPARENT
                })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| s.set_param(p, i as f32))
                .child(
                    text(*l)
                        .font(LABEL)
                        .color(if on { pal::text() } else { pal::muted() }),
                ),
        );
    }
    col()
        .gap(4.0)
        .child(text(info.name).font(LABEL).color(pal::muted()))
        .child(segs)
}

/// A control by kind.
pub fn control(s: &App, p: P) -> El {
    match p.info().kind {
        Kind::Knob | Kind::Bipolar => knob(s, p),
        Kind::Switch => switch(s, p),
        Kind::Choice(_) => choice(s, p),
    }
}

/// A section card: its title, a row of knobs, then rows of switches and choices.
pub fn section(s: &App, sec: Section, title: &str, knobs: &[P], others: &[&[P]]) -> El {
    let acc = accent(sec);
    let head = row()
        .gap(7.0)
        .center_y()
        .child(el().size(10.0, 3.0).radius(1.5).fill(acc))
        .child(text(title.to_uppercase()).font(TITLE).color(pal::text()));
    let mut body = col().gap(10.0).child(head);
    if !knobs.is_empty() {
        let mut r = row();
        for &p in knobs {
            r = r.child(knob(s, p));
        }
        body = body.child(r);
    }
    for line in others {
        let mut r = row().gap(6.0).center_y();
        for &p in *line {
            r = r.child(control(s, p));
        }
        body = body.child(r);
    }
    body.key(format!("section/{title}"))
        .grow(1.0)
        .padding(12.0)
        .radius(12.0)
        .fill(pal::panel())
        .border(1.0, pal::panel_edge())
}
