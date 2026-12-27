//! The global view: the Earth as a ball to spin and as a flat map, one unrolling into the other,
//! with day and night as they are now and the cities with their time.

use crate::cards::{self, Disc};
use crate::cities::City;
use crate::controls::{Drops, icon, press, water};
use crate::face::face;
use crate::material::{mix, step};
use crate::metrics::{BESIDE_RAIL, CONTROL, INSET, TEXT, TOOLBAR};
use crate::rail;
use crate::sky::{self, Place};
use crate::theme::{self, ink_on};
use crate::time::{read, sun, sun_height};
use crate::ui::{Ui, corner, has};
use anti_webui::core::svg::measure_text;
use anti_webui::gpu::{GpuFrame, GpuInit, GpuPaint, gpu_canvas, wgpu};
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::{self as icons, Symbol};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use wgpu::util::DeviceExt;

/// How the Earth is looked at. Angles are radians, lengths logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub centre: (f32, f32),
    /// Pixels per radian in the middle: the radius of the ball.
    pub scale: f32,
    /// 1 is a ball, close to 0 a flat map.
    pub k: f32,
    pub lon: f32,
    pub tilt: f32,
}

impl View {
    /// Where a place is, and how much it faces us: 1 in the middle, 0 at the rim, less behind.
    pub fn place(&self, lat: f32, lon: f32) -> (f32, f32, f32) {
        let (lat, lon) = (lat.to_radians(), lon.to_radians() - self.lon);
        let v = (lat.cos() * lon.sin(), lat.sin(), lat.cos() * lon.cos());
        let (s, c) = self.tilt.sin_cos();
        let (y, z) = (v.1 * c - v.2 * s, v.1 * s + v.2 * c);
        let phi = y.clamp(-1.0, 1.0).asin() * self.k;
        let lam = v.0.atan2(z) * self.k;
        let x = phi.cos() * lam.sin() / self.k;
        let y = phi.sin() / self.k;
        let facing = if lam.abs() >= FRAC_PI_2 {
            -1.0
        } else {
            phi.cos() * lam.cos()
        };
        (
            self.centre.0 + x * self.scale,
            self.centre.1 - y * self.scale,
            facing,
        )
    }

    /// The latitude and longitude of a point of the picture, in degrees, as the shader has them.
    pub fn ground(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let k = self.k;
        let p = (
            (x - self.centre.0) / self.scale,
            (self.centre.1 - y) / self.scale,
        );
        if k >= 0.5 && p.0.hypot(p.1) > 1.0 / k {
            return None;
        }
        let phi = ((p.1 * k).clamp(-1.0, 1.0).asin() / k).clamp(-FRAC_PI_2, FRAC_PI_2);
        let lam = (p.0 * k / (phi * k).cos().max(1e-4)).clamp(-1.0, 1.0).asin() / k;
        let d = (phi.cos() * lam.sin(), phi.sin(), phi.cos() * lam.cos());
        let (s, c) = self.tilt.sin_cos();
        let g = (d.0, d.1 * c + d.2 * s, d.2 * c - d.1 * s);
        let lon = (self.lon + g.0.atan2(g.2)).to_degrees();
        Some((
            g.1.clamp(-1.0, 1.0).asin().to_degrees(),
            (lon + 180.0).rem_euclid(360.0) - 180.0,
        ))
    }
}

/// How the Earth turns to something.
const TURN: Transition = Transition::ms(1000).cubic_bezier(0.1, 0.9, 0.2, 1.0);

/// What the globe is turned to and how close it is.
#[derive(Clone, Copy)]
pub struct Camera {
    pub lon: Animated<f32>,
    pub lat: Animated<f32>,
    pub zoom: Animated<f32>,
    /// 1 for the ball, 0 for the map.
    pub curl: Animated<f32>,
    /// Marks the latest fling, so a new touch stops the one before.
    fling: Signal<u32>,
}

impl Camera {
    pub fn new(at: (f32, f32)) -> Self {
        Self {
            lon: animated(at.1.to_radians()),
            lat: animated((at.0 * 0.6).to_radians()),
            zoom: animated(1.0),
            curl: animated(1.0),
            fling: signal(0),
        }
    }

    /// Turns to a city, the short way round.
    pub fn go(&self, c: &City) {
        self.hold();
        let from = self.lon.get_untracked();
        let way = (c.lon.to_radians() - from + PI).rem_euclid(TAU) - PI;
        self.lon.to(from + way, TURN);
        self.lat.to(c.lat.to_radians().clamp(-1.2, 1.2), TURN);
    }

    fn hold(&self) -> u32 {
        self.fling.update(|f| *f += 1);
        self.fling.get_untracked()
    }

    fn turn(&self, dx: f32, dy: f32, scale: f32) {
        self.lon.set(self.lon.get_untracked() - dx / scale);
        self.lat
            .set((self.lat.get_untracked() + dy / scale).clamp(-1.35, 1.35));
    }

    /// Goes on turning after it was let go, slower and slower.
    fn throw(self, mut speed: (f32, f32), scale: f32) {
        let mine = self.hold();
        fn step(c: Camera, mine: u32, mut v: (f32, f32), scale: f32, last: anti_webui::time::Instant) {
            request_frame(move |now| {
                if !c.fling.is_alive() || c.fling.get_untracked() != mine {
                    return;
                }
                let dt = now.saturating_duration_since(last).as_secs_f32().min(0.05);
                c.turn(v.0 * dt, v.1 * dt, scale);
                let slow = (-dt * 3.2).exp();
                v = (v.0 * slow, v.1 * slow);
                if v.0.hypot(v.1) > 6.0 {
                    step(c, mine, v, scale, now);
                }
            });
        }
        let fast = speed.0.hypot(speed.1);
        if fast > 2600.0 {
            speed = (speed.0 * 2600.0 / fast, speed.1 * 2600.0 / fast);
        }
        step(self, mine, speed, scale, anti_webui::time::Instant::now());
    }

    fn closer(&self, by: f32) {
        self.zoom
            .set((self.zoom.get_untracked() * by).clamp(1.0, 8.0));
    }
}

/// How far `Ui::coming` counts while the world view opens, and how many milliseconds that takes.
pub const LAND: f32 = 1080.0;
pub const TAKES: u64 = 520;
/// It closes by fading, and nothing in it moves.
pub const FADE: Transition = Transition::ms(320).cubic_bezier(0.3, 0.0, 0.4, 1.0);
/// The switch between the globe and the map comes last.
fn settled(t: f32) -> f32 {
    step(LAND - 300.0, LAND - 30.0, t)
}
/// The dot and the name of a city, whose clock left `late` milliseconds after the first one: they
/// come as it lands.
fn named(t: f32, late: f32) -> f32 {
    step(620.0, 860.0, t - late)
}
/// How far the Earth has come up from behind the clocks, and how big it is by then.
fn risen(t: f32) -> f32 {
    step(60.0, 360.0, t)
}
fn grown(t: f32) -> f32 {
    let left = 1.0 - ((t - 40.0) / 760.0).clamp(0.0, 1.0);
    mix(0.93, 1.0, 1.0 - left.powi(3))
}

/// The size of the dot of a city, which its clock ends up as.
const DOT: f32 = 11.0;

/// A clock on its way from its card to its city.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flight {
    /// The middle of the clock in its card, and its size there.
    from: (f32, f32),
    size: f32,
    /// How much later than the first one it goes, in milliseconds.
    late: f32,
}

/// How much later than the first one the clock at `n` goes: one after another, but many together
/// take no longer than six.
fn late(n: usize, count: usize) -> f32 {
    n as f32 * (170.0 / count.saturating_sub(1).max(1) as f32).min(34.0)
}

impl Flight {
    fn new(d: &Disc, n: usize, count: usize) -> Self {
        Self {
            from: d.middle,
            size: d.size,
            late: late(n, count),
        }
    }

    /// Its middle, its size and how visible it is after `t` milliseconds, on its way to a city at
    /// `to`. One that doesn't show there, `lost`, gets smaller until it is gone.
    fn at(&self, t: f32, to: (f32, f32), lost: bool) -> (f32, f32, f32, f32) {
        const GO: Easing = Easing::CubicBezier(0.55, 0.0, 0.2, 1.0);
        const SHRINK: Easing = Easing::CubicBezier(0.3, 0.0, 0.25, 1.0);
        // It gets smaller before it gets there, so that the clocks don't cover each other when
        // they cross.
        let go = GO.apply((t - 60.0 - self.late) / 680.0);
        let shrunk = SHRINK.apply((t - 10.0 - self.late) / 600.0);
        let (dx, dy) = (to.0 - self.from.0, to.1 - self.from.1);
        // A little off the straight line.
        let bow = (go * PI).sin() * 0.1;
        // Clocks that were under the controls at the top were hardly visible there.
        let under = step(0.0, TOOLBAR, self.from.1 + self.size * 0.5);
        (
            self.from.0 + dx * go - dy * bow,
            self.from.1 + dy * go + dx * bow,
            mix(self.size, if lost { 2.0 } else { DOT }, shrunk),
            mix(under, 1.0, step(0.0, 150.0, t))
                * if lost {
                    1.0 - step(0.6, 0.98, go)
                } else {
                    1.0 - step(700.0, 860.0, t - self.late)
                },
        )
    }
}

/// The flat map is at least this much of the height of the world view.
const TALL: f32 = 0.76;

/// The view for a world view of this size, of which the bar at the bottom covers `floor`. `grown`
/// is how big the Earth is while it opens, as a part of its own size.
fn view((w, h): (f32, f32), floor: f32, camera: &Camera, grown: f32) -> View {
    // The Earth goes on under that bar, but what there is to see is above it.
    let h = (h - floor).max(1.0);
    let k = camera.curl.get();
    let zoom = camera.zoom.get();
    // The ball is between the controls and the bottom edge. The map goes from side to side, so the
    // whole world is there at once.
    let (top, bottom) = (TOOLBAR + 8.0, 16.0);
    let room = (h - top - bottom).max(60.0);
    let ball = (w * 0.5 - 16.0).min(room * 0.5).max(30.0);
    // In a window too tall for that it is taller, and goes on past its sides instead: dragging it
    // brings those in.
    let flat = (w / TAU).max(h * TALL / PI);
    let scale = (flat + (ball - flat) * k) * zoom;
    let lat = camera.lat.get();
    // The flat map isn't turned but moved up and down, as far as it reaches past the edges.
    let past = ((PI * scale - h) * 0.5 / scale).max(0.0);
    let shift = lat.clamp(-past, past) * scale;
    // Of what is still left over, more goes to the sea in the north, which is behind the controls.
    let spare = (h - PI * scale).max(0.0);
    let middle = (h * 0.5 + spare * 0.2 + shift) * (1.0 - k) + (top + room * 0.5) * k;
    View {
        centre: (w * 0.5, middle),
        scale: scale * grown,
        k: k.max(0.004),
        lon: camera.lon.get(),
        tilt: lat * k,
    }
}

/// Everything the Earth is drawn from. While it stays the same nothing is drawn.
#[derive(Clone, Copy, PartialEq)]
struct Look {
    view: View,
    sun: (f32, f32),
    /// How far the map goes on past the poles and round the Earth, to fill its panel.
    spill: f32,
    opacity: f32,
    colours: [Color; 4],
}

const EARTH: &str = include_str!("shaders/earth.wgsl");

struct Earth {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

/// The coasts, as how many eighths of a texel each texel is from one (`tools/make_data.py`).
fn land() -> (u32, u32, Vec<u8>) {
    let bytes: &[u8] = include_bytes!("../assets/land.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("the picture comes with the program");
    let mut data = vec![0; reader.output_buffer_size().expect("it fits in memory")];
    let info = reader.next_frame(&mut data).expect("it is whole");
    data.truncate(info.buffer_size());
    (info.width, info.height, data)
}

const UNIFORMS: usize = 28;

impl GpuPaint for Earth {
    type Props = Look;

    fn new(gpu: &GpuInit<'_>) -> Self {
        let device = gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("earth"),
            source: wgpu::ShaderSource::Wgsl(EARTH.into()),
        });
        let (width, height, data) = land();
        let texture = device.create_texture_with_data(
            gpu.queue,
            &wgpu::TextureDescriptor {
                label: Some("land"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &data,
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("land"),
            // Round the Earth, but not over the poles.
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("earth"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(gpu.format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("earth"),
            size: (UNIFORMS * 4) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("earth"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(
                        &texture.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Self {
            pipeline,
            uniforms,
            bind,
        }
    }

    fn render(&mut self, look: &Look, frame: &mut GpuFrame<'_>) {
        let (v, px) = (look.view, frame.scale);
        let (lat, lon) = (look.sun.0.to_radians(), look.sun.1.to_radians());
        let mut data: Vec<f32> = vec![
            v.centre.0 * px,
            v.centre.1 * px,
            v.scale * px,
            v.k,
            v.lon,
            v.tilt,
            look.spill * px,
            look.opacity,
            lat.cos() * lon.sin(),
            lat.sin(),
            lat.cos() * lon.cos(),
            0.0,
        ];
        for c in look.colours {
            data.extend(c.premultiplied());
        }
        debug_assert_eq!(data.len(), UNIFORMS);
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_ne_bytes()).collect();
        frame.queue.write_buffer(&self.uniforms, 0, &bytes);
        let mut pass = frame.begin_pass(Some(wgpu::Color::TRANSPARENT));
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Where the name of a city goes next to its dot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pin {
    x: f32,
    y: f32,
    /// How visible the dot is, and its name.
    dot: f32,
    name: f32,
    /// The top left corner of the name.
    at: (f32, f32),
}

const CHIP: f32 = 28.0;
/// Names stay below the controls.
const CLEAR: f32 = TOOLBAR;
/// The switch between the globe and the map: how wide each part is.
const PART: f32 = 78.0;

/// Places the names so that none covers another or a dot. The first cities choose first, and a
/// name with no room left stays away until there is some.
fn pin(view: &View, room: (f32, f32), cities: &[(&City, f32)]) -> Vec<Pin> {
    let overlaps = |a: &(f32, f32, f32, f32), b: &(f32, f32, f32, f32)| {
        a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
    };
    let spots: Vec<(f32, f32, f32)> = cities
        .iter()
        .map(|(c, _)| view.place(c.lat, c.lon))
        .collect();
    let mut taken: Vec<(f32, f32, f32, f32)> = spots
        .iter()
        .filter(|s| s.2 > 0.1)
        .map(|s| (s.0 - 6.0, s.1 - 6.0, 12.0, 12.0))
        .collect();
    // The switch in the corner is over the names.
    let low = room.1 - INSET - CONTROL;
    taken.push((INSET, low, BESIDE_RAIL + 2.0 * PART, CONTROL));
    spots
        .iter()
        .zip(cities)
        .map(|(&(x, y, facing), (_, w))| {
            let shown = ((facing - 0.08) / 0.16).clamp(0.0, 1.0);
            let choices = [
                (x + 12.0, y - CHIP * 0.5),
                (x - 12.0 - w, y - CHIP * 0.5),
                (x - w * 0.5, y - 12.0 - CHIP),
                (x - w * 0.5, y + 12.0),
            ];
            let free = choices.into_iter().find(|&(cx, cy)| {
                let b = (cx - 3.0, cy - 3.0, w + 6.0, CHIP + 6.0);
                cx > 8.0
                    && cx + w < room.0 - 8.0
                    && cy > CLEAR
                    && cy + CHIP < room.1 - 8.0
                    && !taken.iter().any(|t| overlaps(t, &b))
            });
            if let Some((cx, cy)) = free.filter(|_| shown > 0.0) {
                taken.push((cx, cy, *w, CHIP));
            }
            let inside = y > CLEAR - 10.0 && x > 0.0 && x < room.0 && y < room.1;
            Pin {
                x,
                y,
                dot: if inside { shown } else { 0.0 },
                name: if free.is_some() { shown } else { 0.0 },
                at: free.unwrap_or(choices[0]),
            }
        })
        .collect()
}

fn chip_text() -> Style {
    Style::default()
        .text_size(13.0_f32)
        .font_family(crate::ui::FONT)
        .font_weight(FontWeight::MEDIUM)
}

/// What the world view shows: as seen from its own top left corner when it is all the way open.
#[derive(Clone, Copy)]
struct Scene {
    size: Memo<(f32, f32)>,
    view: Memo<View>,
    sun: Memo<(f32, f32)>,
}

impl Scene {
    fn new(ui: Ui) -> Self {
        let size = memo(move || ui.main());
        Self {
            size,
            view: memo(move || {
                view(size.get(), ui.floor(), &ui.camera, grown(ui.coming.get()))
            }),
            sun: memo(move || {
                ui.minute.get();
                sun(ui.now.get_untracked())
            }),
        }
    }

    /// How light the picture is around a control, from 0 to 1.
    fn light(&self, ui: Ui, [x, y, w, h]: [f32; 4]) -> f32 {
        let (v, s, p) = (self.view.get(), self.sun.get(), ui.pal.get());
        let mut sum = 0.0;
        for i in 0..12 {
            let (column, row) = ((i % 6) as f32, (i / 6) as f32);
            let at = (x + w * (column + 0.5) / 6.0, y + h * (row + 0.5) / 2.0);
            sum += match v.ground(at.0, at.1) {
                None => ink_on(p.ground),
                Some((lat, lon)) => {
                    let t = ((sun_height(s, lat, lon) + 0.1045) / 0.09).clamp(0.0, 1.0);
                    ink_on(p.night_sea.mix(p.day_sea, t))
                }
            };
        }
        sum / 12.0
    }
}

/// Whether what is written on a control in the main section is light, from 0 to 1. It is as the
/// theme has it, but over the map it goes by what is behind the control.
pub fn ink(ui: Ui, at: impl Fn() -> [f32; 4] + 'static) -> Animated<f32> {
    let scene = Scene::new(ui);
    let last = std::cell::Cell::new(ui.scheme.get_untracked().dark);
    follow(
        move || {
            let light = if ui.world.get() {
                let l = scene.light(ui, at());
                // It doesn't go back and forth while the terminator passes.
                if l < 0.4 || (l < 0.54 && last.get()) { 1.0 } else { 0.0 }
            } else if ui.scheme.get().dark {
                1.0
            } else {
                0.0
            };
            last.set(light > 0.5);
            light
        },
        Transition::ms(180).ease_out(),
    )
}

/// The world view, over the whole main section. The clocks leave their cards and land on their
/// cities, while the cards make way for the Earth. It closes by fading, over the cards.
pub fn panel(ui: Ui) -> Show {
    show(
        move || ui.world.get() || ui.there.get() > 0.0,
        move || {
            let scene = Scene::new(ui);
            div()
                .absolute()
                .inset(0.0)
                .overflow_hidden()
                .on_pointer_down(|e| e.stop_propagation())
                .dyn_style(move |s| {
                    let s = s.rounded(corner(ui)).opacity(ui.there.get());
                    if ui.world.get() { s } else { s.pointer_events_none() }
                })
                .child(div().absolute().inset(0.0).dyn_style(move |s| {
                    s.bg(ui.pal.get().ground)
                        .opacity(step(0.0, 200.0, ui.coming.get()))
                }))
                .child(world(ui, scene))
                .child(switch(ui, scene))
        },
    )
}

/// Changes between the ball and the flat map.
fn switch(ui: Ui, scene: Scene) -> Div {
    const W: f32 = PART;
    const H: f32 = CONTROL;
    const PAD: f32 = 28.0;
    /// Between the glass and the solid part in it.
    const IN: f32 = 3.0;
    let camera = ui.camera;
    let map = signal(camera.curl.get_untracked() < 0.5);
    let light = ink(ui, move || {
        let (_, h) = scene.size.get();
        let x = rail::beside(scene.size.get(), ui.floor());
        [x, h - ui.floor() - INSET - H, 2.0 * W, H]
    });
    let at = follow(move || if map.get() { 1.0 } else { 0.0 }, ui.home());
    let part = move |is_map: bool, symbol: &'static Symbol, name: &'static str| {
        let b = div()
            .w(W)
            .h(H)
            .rounded(H * 0.5)
            .flex()
            .items_center()
            .justify_center()
            .gap(5.0_f32)
            .text_size(TEXT)
            .font_weight(FontWeight::SEMIBOLD)
            .dyn_style(move |s| {
                // The solid part has the colour of what is written on the glass, so what is
                // written on it has the other one.
                let t = if is_map { at.get() } else { 1.0 - at.get() };
                let (glass, solid) = (light.get(), 1.0 - light.get());
                s.text_color(theme::ink(glass + (solid - glass) * t.clamp(0.0, 1.0)))
            })
            .child(icon(symbol, 18.0))
            .child(name)
            .access(move |a| {
                a.role(Role::Radio)
                    .label(name)
                    .checked(map.get() == is_map)
            })
            .on_click(move |_| {
                map.set(is_map);
                camera.hold();
                camera.zoom.to(1.0, TURN);
                camera.curl.to(
                    if is_map { 0.0 } else { 1.0 },
                    Transition::ms(1100).cubic_bezier(0.6, 0.0, 0.2, 1.0),
                );
            });
        press(ui, b)
    };
    div()
        .absolute()
        .w(2.0 * W + 2.0 * PAD)
        .h(H + 2.0 * PAD)
        .pointer_events_none()
        .dyn_style(move |s| {
            s.left(rail::beside(scene.size.get(), ui.floor()) - PAD)
                .bottom(ui.floor() + INSET - PAD)
                .opacity(settled(ui.coming.get()))
        })
        .child(
            water(ui, move || {
                Drops::one([PAD + W, PAD + H * 0.5, W, H * 0.5], light.get())
            })
            .absolute()
            .inset(0.0),
        )
        .child(
            div()
                .absolute()
                .top(PAD + IN)
                .w(W - 2.0 * IN)
                .h(H - 2.0 * IN)
                .rounded(H * 0.5 - IN)
                .dyn_style(move |s| {
                    s.left(PAD + IN + W * at.get()).bg(theme::ink(light.get()))
                }),
        )
        .child(
            div()
                .absolute()
                .left(PAD)
                .top(PAD)
                .flex()
                .pointer_events_auto()
                .access(|a| a.role(Role::RadioGroup).label("Kind of map"))
                .child(part(false, icons::PUBLIC, "Globe"))
                .child(part(true, icons::MAP, "Map")),
        )
}

fn world(ui: Ui, scene: Scene) -> Div {
    let camera = ui.camera;
    let at = scene.view;

    // The kept cities, and the one that was looked up if it isn't one of them.
    let shown = memo(move || {
        let mut list = ui.cities.get();
        if let Some(c) = ui.visiting.get()
            && !has(&list, c)
        {
            // It is what was asked for, so it chooses its place first.
            list.insert(0, c);
        }
        list
    });
    let kept = move |c: &'static City| has(&ui.cities.get(), c);
    let widths = memo(move || {
        let list = shown.get();
        list.iter()
            .map(|c| {
                let name = measure_text(c.name, &chip_text().font_weight(FontWeight::SEMIBOLD)).0;
                let more = if kept(c) { 0.0 } else { 26.0 };
                (name + 38.0 + 6.0 + 22.0 + more).ceil()
            })
            .collect::<Vec<f32>>()
    });
    let pins = memo(move || {
        let list = shown.get();
        let with: Vec<(&City, f32)> = list.iter().copied().zip(widths.get()).collect();
        let (w, h) = scene.size.get();
        pin(&at.get(), (w, h - ui.floor()), &with)
    });

    let earth = gpu_canvas::<Earth>(move || {
        let p = ui.pal.get();
        let v = at.get();
        Look {
            view: v,
            sun: scene.sun.get(),
            spill: 2000.0 * (1.0 - v.k / 0.25).clamp(0.0, 1.0).powi(3),
            opacity: risen(ui.coming.get()),
            colours: [p.day_sea, p.day_land, p.night_sea, p.night_land],
        }
    })
    .absolute()
    .inset(0.0);

    let touch = div()
        .absolute()
        .inset(0.0)
        .cursor(CursorIcon::Grab)
        .focusable()
        .access(|a| a.label("World map. Arrow keys turn it, plus and minus zoom."))
        .grab_threshold(0.0)
        .on_grab(move |e| {
            let scale = untrack(|| at.get()).scale;
            match e.phase {
                GrabPhase::Start => {
                    camera.hold();
                }
                GrabPhase::Move => camera.turn(e.delta.x, e.delta.y, scale),
                GrabPhase::End => {
                    camera.throw((e.velocity.x, e.velocity.y), scale);
                }
                GrabPhase::Cancel => {}
            }
        })
        .on_scroll(move |e| {
            camera.hold();
            camera.closer((-e.delta_y / 480.0).exp());
        })
        .on_pinch(move |e| {
            camera.hold();
            camera.closer(e.scale);
        })
        .on_key_down(move |e| {
            let step = 60.0;
            let by = |x: f32, y: f32| {
                camera.hold();
                let s = untrack(|| at.get()).scale;
                let home = ui.home();
                camera.lon.spring_to(camera.lon.get_untracked() + x / s, home);
                camera.lat.spring_to(
                    (camera.lat.get_untracked() + y / s).clamp(-1.35, 1.35),
                    home,
                );
            };
            match &e.key {
                Key::Named(NamedKey::ArrowLeft) => by(-step, 0.0),
                Key::Named(NamedKey::ArrowRight) => by(step, 0.0),
                Key::Named(NamedKey::ArrowUp) => by(0.0, step),
                Key::Named(NamedKey::ArrowDown) => by(0.0, -step),
                Key::Character(c) if c == "+" || c == "=" => camera.closer(1.25),
                Key::Character(c) if c == "-" => camera.closer(0.8),
                _ => return,
            }
            e.prevent_default();
            e.stop_propagation();
        });

    let discs = cards::discs(ui);
    let order: Vec<&'static City> = discs.iter().map(|d| d.city).collect();
    let here = crate::time::here();
    let names = for_each(
        move || shown.get(),
        |c| (c.name, c.zone, c.lat.to_bits()),
        move |c| {
            let n = order.iter().position(|o| std::ptr::eq(*o, c));
            let after = late(n.unwrap_or(0), order.len());
            let index = memo(move || shown.get().iter().position(|l| std::ptr::eq(*l, c)));
            let mine = memo(move || index.get().and_then(|i| pins.get().get(i).copied()));
            let width = memo(move || index.get().and_then(|i| widths.get().get(i).copied()));
            let zone = jiff::tz::TimeZone::get(c.zone).unwrap_or(jiff::tz::TimeZone::UTC);
            let here = here.clone();
            let clock = move || {
                ui.minute.get();
                read(ui.now.get_untracked(), &zone, &here).clock()
            };
            let hover = Interaction::new();
            let dot = div()
                .absolute()
                .size(DOT)
                .rounded(DOT * 0.5)
                .border(2.0_f32)
                .dyn_style(move |s| {
                    let p = ui.pal.get();
                    let Some(m) = mine.get().filter(|m| m.dot > 0.0) else {
                        return s.hidden();
                    };
                    s.left(m.x - DOT * 0.5)
                        .top(m.y - DOT * 0.5)
                        .opacity(m.dot * named(ui.coming.get(), after))
                        .bg(p.accent)
                        .border_color(p.ground)
                });
            let add = show(
                move || !kept(c),
                move || {
                    div()
                        .size(22.0)
                        .rounded(11.0_f32)
                        .flex()
                        .items_center()
                        .justify_center()
                        .dyn_style(move |s| {
                            let p = ui.pal.get();
                            s.bg(p.accent).text_color(p.ground)
                        })
                        .child(icon(icons::KEEP, 16.0))
                        .access(move |a| a.role(Role::Button).label(format!("Pin {}", c.name)))
                        .on_click(move |e| {
                            e.stop_propagation();
                            ui.add(c);
                        })
                },
            );
            let chip = div()
                .absolute()
                .h(CHIP)
                .rounded(CHIP * 0.5)
                .pl(11.0_f32)
                .pr(move_right(kept(c)))
                .flex()
                .items_center()
                .gap(6.0_f32)
                .whitespace_nowrap()
                .cursor(CursorIcon::Pointer)
                .style(&chip_text())
                .shadow(BoxShadow {
                    offset_x: 0.0,
                    offset_y: 2.0,
                    blur: 8.0,
                    spread: 0.0,
                    color: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.22 },
                    inset: false,
                })
                .interaction(hover)
                .dyn_style(move |s| {
                    let p = ui.pal.get();
                    let Some(m) = mine.get().filter(|m| m.name > 0.0) else {
                        return s.hidden();
                    };
                    s.left(m.at.0)
                        .top(m.at.1)
                        .w(width.get().unwrap_or(80.0))
                        .opacity(m.name * named(ui.coming.get(), after))
                        .bg(if hover.hovered() { p.raised } else { p.card })
                        .text_color(p.ink)
                })
                .child(text(c.name).font_weight(FontWeight::SEMIBOLD))
                .child(
                    text(clock).dyn_style(move |s| s.text_color(ui.pal.get().muted)),
                )
                .child(div().flex_1())
                .child(add)
                .access(move |a| a.role(Role::Button).label(format!("Turn to {}", c.name)))
                .on_click(move |_| camera.go(c));
            fragment([dot, press(ui, chip)])
        },
    );

    // Where each clock lands: on the dot of its city, or behind the rim of the ball for one that is
    // on the far side.
    let spot = move |c: &'static City| {
        let v = at.get();
        let (x, y, _) = v.place(c.lat, c.lon);
        let n = shown.get().iter().position(|l| std::ptr::eq(*l, c));
        let there = n.and_then(|n| pins.get().get(n).copied());
        if there.is_some_and(|p| p.dot > 0.0) {
            return ((x, y), false);
        }
        if v.k < 0.5 {
            return ((x, y), true);
        }
        let (dx, dy) = (x - v.centre.0, y - v.centre.1);
        let out = v.scale / v.k / dx.hypot(dy).max(1.0);
        ((v.centre.0 + dx * out, v.centre.1 + dy * out), true)
    };
    let landing = memo(move || ui.coming.get() < LAND);
    let clocks = show(
        move || landing.get(),
        move || {
            let count = discs.len();
            fragment(discs.iter().enumerate().map(|(n, d)| {
                let (flight, c) = (Flight::new(d, n, count), d.city);
                let zone = jiff::tz::TimeZone::get(c.zone).unwrap_or(jiff::tz::TimeZone::UTC);
                let here = crate::time::here();
                let reading = move || {
                    ui.minute.get();
                    read(ui.now.get_untracked(), &zone, &here)
                };
                let (over, d) = (sky::over(ui, (c.lat, c.lon)), *d);
                let now = memo(move || {
                    let (to, lost) = spot(c);
                    flight.at(ui.coming.get(), to, lost)
                });
                let ink = sky::ink(move || over.get().ink((d.down + d.size * 0.5) / d.tall));
                // It takes its part of the sky along, and that gets smaller with it.
                div()
                    .fill(move || {
                        let size = now.get().2;
                        let by = size / d.size;
                        sky::paint(
                            ui,
                            &over.get(),
                            Place {
                                above: d.down * by,
                                tall: d.tall * by,
                                middle: (size * 0.5, size * 0.5),
                                radius: size * 0.5,
                                grain: by,
                                lift: 0.0,
                            },
                        )
                    })
                    .child(face(ui, reading, move || ink.get()).absolute().inset(0.0))
                    .absolute()
                    .pointer_events_none()
                    .dyn_style(move |s| {
                        let (x, y, size, seen) = now.get();
                        s.left(x - size * 0.5)
                            .top(y - size * 0.5)
                            .size(size)
                            .rounded(size * 0.5)
                            .opacity(seen)
                    })
            }))
        },
    );

    div()
        .absolute()
        .inset(0.0)
        .overflow_hidden()
        .select_none()
        .child(earth)
        .child(touch)
        .child(names)
        .child(clocks)
}

fn move_right(kept: bool) -> f32 {
    if kept { 11.0 } else { 3.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(k: f32, lon: f32, tilt: f32) -> View {
        View {
            centre: (400.0, 300.0),
            scale: 200.0,
            k,
            lon: lon.to_radians(),
            tilt: tilt.to_radians(),
        }
    }

    #[test]
    fn the_shader_is_valid() {
        wgpu::naga::front::wgsl::parse_str(EARTH).unwrap();
    }

    #[test]
    fn clocks_leave_their_cards_and_land_on_their_cities() {
        for count in [1, 6, 40] {
            for n in [0, count / 2, count - 1] {
                let disc = Disc {
                    city: crate::cities::find("Rome", "Europe/Rome").unwrap(),
                    middle: (120.0, 170.0),
                    size: 176.0,
                    down: 22.0,
                    tall: 280.0,
                };
                let f = Flight::new(&disc, n, count);
                assert_eq!(f.at(0.0, (700.0, 500.0), false), (120.0, 170.0, 176.0, 1.0));
                // They are there before their dots take over, and gone when it is over.
                let (x, y, size, seen) = f.at(f.late + 700.0, (700.0, 500.0), false);
                assert!((x - 700.0).abs() < 2.0 && (y - 500.0).abs() < 2.0, "{x} {y}");
                assert!((size - DOT).abs() < 0.1 && seen > 0.9, "{size} {seen}");
                assert_eq!(f.at(LAND, (700.0, 500.0), false).3, 0.0);
                assert_eq!(f.at(LAND, (700.0, 500.0), true).3, 0.0);
                assert_eq!(named(LAND, f.late), 1.0);
            }
        }
        assert_eq!((risen(LAND), grown(LAND), settled(LAND)), (1.0, 1.0, 1.0));
    }

    #[test]
    fn puts_cities_where_the_picture_has_them() {
        for k in [1.0, 0.7, 0.4, 0.1, 0.004] {
            for (lat, lon) in [(41.9, 12.5), (-33.9, 151.2), (64.1, -21.9), (0.0, 0.0)] {
                let v = at(k, lon - 30.0, 20.0 * k);
                let (x, y, facing) = v.place(lat, lon);
                assert!(facing > 0.0);
                let back = v.ground(x, y).unwrap();
                assert!((back.0 - lat).abs() < 0.2, "{k} {lat} {back:?}");
                assert!((back.1 - lon).abs() < 0.2, "{k} {lon} {back:?}");
            }
        }
    }

    #[test]
    fn hides_the_far_side_of_the_ball_but_not_of_the_map() {
        assert!(at(1.0, 0.0, 0.0).place(0.0, 170.0).2 < 0.0);
        assert!(at(0.004, 0.0, 0.0).place(0.0, 170.0).2 > 0.0);
    }

    #[test]
    fn a_flat_map_is_a_grid() {
        let v = at(0.004, 0.0, 0.0);
        let (x, y, _) = v.place(45.0, 90.0);
        assert!((x - (400.0 + 200.0 * FRAC_PI_2)).abs() < 0.5);
        assert!((y - (300.0 - 200.0 * PI / 4.0)).abs() < 0.5);
    }

    #[test]
    fn names_never_cover_each_other() {
        let find = |n: &str, z: &str| crate::cities::find(n, z).unwrap();
        let list = [
            (find("Rome", "Europe/Rome"), 90.0),
            (find("Milan", "Europe/Rome"), 90.0),
            (find("Paris", "Europe/Paris"), 90.0),
            (find("London", "Europe/London"), 100.0),
            (find("Tokyo", "Asia/Tokyo"), 100.0),
        ];
        let v = at(1.0, 10.0, 30.0);
        let pins = pin(&v, (800.0, 600.0), &list);
        assert_eq!(pins[4].dot, 0.0, "Tokyo is on the far side");
        for (i, a) in pins.iter().enumerate().filter(|(_, p)| p.name > 0.0) {
            for (j, b) in pins.iter().enumerate().filter(|(_, p)| p.name > 0.0) {
                let apart = a.at.0 + list[i].1 <= b.at.0
                    || b.at.0 + list[j].1 <= a.at.0
                    || a.at.1 + CHIP <= b.at.1
                    || b.at.1 + CHIP <= a.at.1;
                assert!(i == j || apart);
            }
        }
    }
}
