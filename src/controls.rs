//! What the buttons are made of.

use crate::material::Flow;
use crate::ui::Ui;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::Symbol;
use std::cell::RefCell;
use std::collections::HashSet;

/// An icon in the colour of the text around it.
pub fn icon(symbol: &'static Symbol, size: f32) -> Div {
    thread_local! {
        static KNOWN: RefCell<HashSet<&'static str>> = RefCell::default();
    }
    if KNOWN.with(|k| k.borrow_mut().insert(symbol.family)) {
        register_font_as(symbol.font, symbol.family).expect("the icons are fonts");
    }
    div()
        .size(size)
        .flex_none()
        .font_family(symbol.family)
        .text_size(size)
        .line_height(LineHeight::Relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .text_align(TextAlign::Center)
        .child(symbol.ch.to_string())
}

/// Something to press: reachable from the keyboard, with a ring when it was reached that way.
pub fn press(ui: Ui, d: Div) -> Div {
    let ring = signal(false);
    d.focusable()
        .cursor(CursorIcon::Pointer)
        .on_focus_visible(move |v| ring.set(v))
        .dyn_style(move |s| {
            if ring.get() {
                ringed(s, ui)
            } else {
                s
            }
        })
}

/// The ring around what the keyboard is at.
pub fn ringed(s: Style, ui: Ui) -> Style {
    s.outline(3.0_f32)
        .outline_offset(1.0_f32)
        .outline_color(ui.pal.get().accent.with_alpha(0.75))
}

pub const PIECES: usize = 6;

#[derive(ShaderParams, Clone, Copy)]
struct WaterParams {
    /// The middle and half the size of each piece. One without a height isn't there.
    pieces: [[f32; 4]; PIECES],
    /// Whether what is written on each is light.
    inks: [[f32; 4]; PIECES],
    lens: [f32; 4],
    look: [f32; 4],
    shape: [f32; 4],
    deep: [f32; 3],
    pale: [f32; 3],
}

static WATER: Shader<WaterParams> = Shader::new("water", include_str!("shaders/water.wgsl"));

/// Water glass in the shape of `pieces`, over whatever the window has drawn before it. `wet` is
/// how much they reach for each other, from 0 to 1: at rest every piece is crisp. The middle value
/// says for each piece whether what is written on it is light, and so the glass dark.
pub fn water(ui: Ui, f: impl Fn() -> ([[f32; 4]; PIECES], [f32; PIECES], f32) + 'static) -> Div {
    div().pointer_events_none().fill(move || {
        let m = ui.mats.get().water;
        let p = ui.pal.get();
        let (pieces, inks, wet) = f();
        let back = Image::backdrop();
        WATER
            .params(WaterParams {
                pieces,
                inks: inks.map(|i| [i, 0.0, 0.0, 0.0]),
                lens: [m.bend(), m.rim(), m.split(), m.softness_px()],
                look: [
                    m.highlight / 100.0,
                    m.frost / 100.0,
                    m.hint(),
                    m.border / 100.0,
                ],
                shape: [m.radius(), m.merge_distance * wet, 0.0, 0.0],
                deep: p.deep,
                pale: p.pale,
            })
            .inputs([
                back.clone(),
                back.clone().blur(m.sigma().max(0.3)),
                back.blur(14.0),
            ])
            .reach(m.bend() * 60.0 + m.split() + 2.0)
    })
}

#[derive(ShaderParams, Clone, Copy)]
struct FrostedParams {
    /// The middle and half the size.
    place: [f32; 4],
    lens: [f32; 4],
    look: [f32; 4],
    deep: [f32; 3],
    pale: [f32; 3],
    dark: f32,
}

static FROSTED: Shader<FrostedParams> =
    Shader::new("frosted", include_str!("shaders/frosted.wgsl"));

/// A capsule of frosted glass, over whatever the window has drawn before it.
pub fn frosted(ui: Ui, at: impl Fn() -> [f32; 4] + 'static) -> Div {
    div().pointer_events_none().fill(move || {
        let m = ui.mats.get().frosted;
        let p = ui.pal.get();
        let back = Image::backdrop();
        FROSTED
            .params(FrostedParams {
                place: at(),
                lens: [m.bend(), m.rim(), m.split(), m.softness_px()],
                look: [
                    m.highlight / 100.0,
                    m.grain / 100.0,
                    m.system_colour / 100.0,
                    m.border / 100.0,
                ],
                deep: p.deep,
                pale: p.pale,
                dark: p.dark,
            })
            .inputs([back.clone().blur(m.sigma().max(0.3)), back.blur(24.0)])
            .reach(m.bend() * 72.0 + m.split() + 2.0)
    })
}

/// How a piece of water glass answers the pointer: it swells a little under it, gives when it is
/// pressed and springs back. The less flow, the less of that.
pub fn swell(ui: Ui, i: Interaction) -> Animated<f32> {
    let spring = ui.home();
    follow(
        move || {
            let loose = Flow::of(ui.mats.get().water.flow).loose();
            match (i.pressed(), i.hovered()) {
                (true, _) => -0.5 - 2.0 * loose,
                (_, true) => 1.5 * loose,
                _ => 0.0,
            }
        },
        spring,
    )
}

#[cfg(test)]
#[test]
fn the_shaders_are_valid() {
    anti_webui::wgpu::check_shader(&WATER).unwrap();
    anti_webui::wgpu::check_shader(&FROSTED).unwrap();
}
