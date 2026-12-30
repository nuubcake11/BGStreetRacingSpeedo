#[path = "editor.rs"]
mod editor;
use super::{Canvas, Rgb};
use crate::telemetry::{Gauges, Instruments, sails_or_flies};

use std::{sync::Mutex, time::Instant};
const STYLES: [&str; 4] = ["BG_Standard", "BG_Pulse", "BG_Frost", "BG_Apex"];
const W: u32 = 480;
const H: u32 = 340;
const ICE: Rgb = [0.39, 0.98, 1.];
const RED: Rgb = [1., 0.17, 0.14];
const INK: Rgb = [0.045, 0.065, 0.11];
const WHITE: Rgb = [0.97, 0.99, 1.];
type Point = (f32, f32);

/// Colours the player can change in each style: main, accent, detail.
const SLOTS: [&str; 3] = ["main", "accent", "detail"];
const COLORS: [[Rgb; 3]; STYLES.len()] = [
    [ICE, RED, WHITE],
    [editor::LIME, RED, WHITE],
    [BLUE, [1., 0.24, 0.13], WHITE],
    [AQUA, [1., 0.15, 0.24], WHITE],
];
/// Darkest brightness on offer, so no part of a dial can vanish.
const DARKEST: i32 = 20;
/// Hue in degrees, saturation and brightness in percent.
type Hsv = (i32, i32, i32);

struct Palette {
    main: Rgb,
    accent: Rgb,
    detail: Rgb,
    base: [Rgb; 3],
}
impl Palette {
    fn new(style: usize, custom: [Option<Hsv>; 3]) -> Self {
        let base = COLORS[style];
        let pick = |i: usize| custom[i].map_or(base[i], rgb);
        Self {
            main: pick(0),
            accent: pick(1),
            detail: pick(2),
            base,
        }
    }
    /// A fixed colour of the style, moved along with the main colour.
    fn near_main(&self, col: Rgb) -> Rgb {
        shift(col, self.base[0], self.main)
    }
    fn near_accent(&self, col: Rgb) -> Rgb {
        shift(col, self.base[1], self.accent)
    }
}
fn shift(col: Rgb, from: Rgb, to: Rgb) -> Rgb {
    if from == to {
        return col;
    }
    let [c, f, t] = [col, from, to].map(to_hsv);
    from_hsv(
        c[0] + t[0] - f[0],
        (c[1] * t[1] / f[1]).min(1.),
        (c[2] * t[2] / f[2]).min(1.),
    )
}
fn rgb((h, s, v): Hsv) -> Rgb {
    from_hsv(h as f32, s as f32 / 100., v as f32 / 100.)
}
fn from_hsv(h: f32, s: f32, v: f32) -> Rgb {
    [5., 3., 1.].map(|n| {
        let k = (n + h / 60.).rem_euclid(6.);
        v - v * s * k.min(4. - k).clamp(0., 1.)
    })
}
/// Hue in degrees, saturation and value in `0..=1`.
fn to_hsv([r, g, b]: Rgb) -> [f32; 3] {
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if d <= 0. {
        0.
    } else if max == r {
        (g - b) / d
    } else if max == g {
        (b - r) / d + 2.
    } else {
        (r - g) / d + 4.
    };
    [
        (h * 60.).rem_euclid(360.),
        if max > 0. { d / max } else { 0. },
        max,
    ]
}
/// `ink`, or white where the player's colour `plate` is too dark to read it on.
fn ink_on(plate: Rgb, ink: Rgb) -> Rgb {
    if 0.2126 * plate[0] + 0.7152 * plate[1] + 0.0722 * plate[2] < 0.35 {
        WHITE
    } else {
        ink
    }
}
fn spoke(c: &mut Canvas, p: Point, a: f32, r: f32, end: f32, w: f32, col: Rgb, alpha: f32) {
    let (s, t) = a.to_radians().sin_cos();
    let pt = |d: f32, h: f32| (p.0 + t * d - s * h, p.1 + s * d + t * h);
    c.polygon_alpha(&[pt(r, w), pt(end, w), pt(end, -w), pt(r, -w)], col, alpha);
}
fn needle(c: &mut Canvas, p: Point, a: f32, len: f32, w: f32, col: Rgb) {
    c.disc(p, w * 3.6, |c, x, y, _, _, d| {
        c.over(x, y, INK, (w * 3.6 - d).clamp(0., 1.))
    });
    let (s, t) = a.to_radians().sin_cos();
    let pt = |d: f32, h: f32| (p.0 + t * d - s * h, p.1 + s * d + t * h);
    c.polygon(
        &[
            pt(-5. * w, w),
            pt(len, 0.85),
            pt(len, -0.85),
            pt(-5. * w, -w),
        ],
        col,
    );
}
fn render(
    buf: &mut [u8],
    dims: (u32, u32),
    speed: u32,
    gear: &str,
    rpm: f32,
    nos: f32,
    boost: f32,
    unit: &str,
    pal: &Palette,
    show: Gauges,
) {
    buf.fill(0);
    let c = &mut Canvas::new(buf, dims.0 as i32, dims.1 as i32);
    c.scale = dims.0 as f32 / W as f32;
    let p = (300., 173.);
    if show.rpm() {
        c.disc(p, 169., |c, x, y, _, _, d| {
            c.over(x, y, INK, 0.43 * ((169. - d) / 30.).clamp(0., 1.))
        });
        for i in 0..=20 {
            let a = 150. + 12. * i as f32;
            if i >= 15 && i < 20 {
                for j in 0..12 {
                    spoke(c, p, a + j as f32, 147., 162., 1.48, pal.accent, 0.52);
                }
            }
            let major = i % 2 == 0;
            let r = if major { 135. } else { 146. };
            spoke(c, p, a, r, 160., 4., pal.main, 0.13);
            spoke(
                c,
                p,
                a,
                r,
                160.,
                if major { 1.95 } else { 1. },
                pal.main,
                1.,
            );
            if major {
                let (s, t) = a.to_radians().sin_cos();
                c.text(
                    &[(&(i / 2).to_string(), pal.main)],
                    p.0 + 111. * t,
                    p.1 + 111. * s - 9.,
                    1.32,
                    0.,
                );
            }
        }
        c.text(&[("RPM", pal.main)], 300., 102., 1., 0.);
        c.text(&[("x1000", pal.main)], 300., 120., 0.72, 0.);
        needle(c, p, 150. + rpm * 0.024, 154., 5., pal.accent);
    } else {
        c.rrect((218., 232.), (382., 339.), 14., INK, 0.43, None);
    }
    if show.road() {
        c.text(&[(gear, pal.accent)], 300., 200., 2.15, 0.);
    }
    c.rrect((226., 240.), (374., 308.), 10., pal.detail, 0.32, None);
    c.rrect((230., 244.), (370., 304.), 7., pal.detail, 0.98, None);
    for (i, b) in format!("{:03}", speed.min(999)).bytes().enumerate() {
        let mask = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111][(b - 48) as usize];
        let x = 262. + 38. * i as f32;
        for (j, (u, v, a)) in [
            (0., -21., 0.),
            (13., -10.5, 90.),
            (13., 10.5, 90.),
            (0., 21., 0.),
            (-13., 10.5, 90.),
            (-13., -10.5, 90.),
            (0., 0., 0.),
        ]
        .into_iter()
        .enumerate()
        {
            let l = if a == 0. { 12. } else { 9.5 };
            spoke(
                c,
                (x + u, 274. + v),
                a,
                -l,
                l,
                2.7,
                ink_on(pal.detail, INK),
                if mask & (1 << j) != 0 { 0.92 } else { 0.075 },
            );
        }
    }
    c.text(&[(unit, pal.main)], 300., 315., 1.16, 0.);
    if !show.road() {
        return;
    }
    for (y, label, value) in [(103., "N2O", nos), (254., "BOOST", boost)] {
        let q = (67., y);
        c.disc(q, 64., |c, x, y, _, _, d| {
            c.over(x, y, INK, 0.46 * ((64. - d) / 10.).clamp(0., 1.))
        });
        if label == "N2O" {
            for j in 0..224 {
                if j % 45 < 42 {
                    spoke(
                        c,
                        q,
                        158. + j as f32,
                        52.,
                        59.,
                        0.56,
                        if j < 25 { pal.main } else { pal.detail },
                        1.,
                    );
                }
            }
        } else {
            for j in 0..=16 {
                spoke(
                    c,
                    q,
                    150. + 15. * j as f32,
                    if j % 4 == 0 { 44. } else { 51. },
                    57.,
                    1.5,
                    if j == 0 || j == 16 {
                        pal.main
                    } else {
                        pal.detail
                    },
                    1.,
                );
            }
        }
        needle(
            c,
            q,
            if label == "N2O" {
                158. + 224. * value
            } else {
                150. + 240. * value
            },
            54.,
            2.6,
            pal.accent,
        );
        if label == "BOOST" {
            boost_face(c, q, pal.detail);
        } else {
            nitro_icon(c, q.0, q.1 - 28., pal);
        }
        c.text(
            &[(label, pal.main)],
            67.,
            y + if label == "BOOST" { 37. } else { 40. },
            if label == "BOOST" { 0.9 } else { 1. },
            0.,
        );
    }
}
use std::sync::atomic::{AtomicBool, Ordering};
static W_DOWN: AtomicBool = AtomicBool::new(false);

// Once W is used, ignore residual transmission throttle until the vehicle changes.
#[derive(Default)]
struct BoostInput {
    keyboard: bool,
}
impl BoostInput {
    fn target(&mut self, w: bool, throttle: f32) -> f32 {
        self.keyboard |= w;
        if self.keyboard {
            u8::from(w) as f32
        } else {
            throttle
        }
    }
}
#[test]
fn coast_with_stale_full_throttle() {
    let mut input = BoostInput::default();
    assert_eq!(input.target(false, 0.42), 0.42);
    let mut level = 0.;
    for _ in 0..120 {
        level = pressure(level, input.target(true, 0.), 1. / 60.);
    }
    assert!(level > 0.99);
    for _ in 0..30 {
        let next = pressure(level, input.target(false, 1.), 1. / 60.);
        assert!(next < level);
        level = next;
    }
    assert!(level < 0.03);
    assert!(pressure(level, input.target(true, 0.), 1. / 60.) > level);
}
fn pressure(old: f32, gas: f32, dt: f32) -> f32 {
    let tau = if gas > old { 0.24 } else { 0.14 };
    old + (gas - old) * (1. - (-dt / tau).exp())
}

pub struct Frame<'a> {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub dst_w: u32,
    pub dst_h: u32,
    pub rgba: &'a [u8],
    pub changed: bool,
}
#[derive(Default)]
pub struct SpeedoCanvas {
    buf: Vec<u8>,
    last: Option<Instant>,
    car: Option<u32>,
    boost: f32,
    input: BoostInput,
    shift: ShiftDip,
    slip: SlipLight,
    rpm: f32,
    previous: Option<Layout>,
    composite: Vec<u8>,
    size: (u32, u32),
}
pub fn visible(base: usize) -> bool {
    let l = layout();
    base != 0 && !l.hidden && (l.edit || crate::read_mem::<u8>(base + 0x856_87f7) == Some(1))
}
impl SpeedoCanvas {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn draw(&mut self, sw: u32, sh: u32, base: usize) -> Option<Frame<'_>> {
        let l = layout();
        if l.hidden
            || sw == 0
            || sh == 0
            || (!l.edit && !unsafe { crate::telemetry::gameplay_view(base) }.0)
        {
            return None;
        }
        let (rw, rh) = if l.edit {
            editor::dimensions(sw, sh)
        } else {
            (sw, sh)
        };
        let (dw, dh, _, _) = l.rect(rw, rh);
        let dims = if dw > 1440 {
            (1440, l.height() * 1440 / l.width())
        } else {
            (dw.max(1), dh.max(1))
        };
        let now = Instant::now();
        let dt = self
            .last
            .map_or(1., |t| now.duration_since(t).as_secs_f32());
        let changed = dt >= 0.015 || self.previous != Some(l) || self.size != (sw, sh);
        if changed {
            let live = if !l.edit || crate::read_mem::<u8>(base + 0x856_87f7) == Some(1) {
                crate::telemetry::instruments(base).and_then(|i| {
                    let speed =
                        crate::read_mem::<f32>(base + 0x9e2_a960).filter(|v| v.is_finite())?;
                    let nos = crate::read_mem::<f32>(base + 0x74d_fc8c)
                        .filter(|v| v.is_finite())
                        .unwrap_or(0.)
                        .clamp(0., 1.);
                    Some((i, speed, nos))
                })
            } else {
                None
            };
            let (now_in, speed, nos) = live.or_else(|| {
                l.edit.then(|| {
                    let parked = Instruments {
                        id: u32::MAX,
                        gear: "N".into(),
                        rpm: 0.,
                        gas: 0.,
                        veh: 0,
                        kind: None,
                        show: Gauges::All,
                    };
                    (parked, 0., 0.)
                })
            })?;
            let Instruments {
                id: car,
                gear,
                rpm,
                gas,
                veh,
                kind,
                show,
            } = now_in;
            if self.car != Some(car) || dt > 0.5 {
                self.rpm = rpm;
                self.boost = 0.;
                self.shift = ShiftDip::default();
                self.slip = SlipLight::default();
            }
            if self.car != Some(car) {
                self.input = BoostInput::default();
                if veh != 0 {
                    crate::log(&format!(
                        "bgstreesracingspeedo: vehicle type {kind:?}, gauges {show:?}"
                    ));
                }
            }
            self.car = Some(car);
            let gas = self.input.target(W_DOWN.load(Ordering::Relaxed), gas);
            let target = self.shift.target(&gear, rpm, gas, dt);
            self.boost = shift_pressure(self.boost, target, gas, dt.min(0.1));
            self.rpm += (rpm - self.rpm) * (1. - (-dt / 0.062).exp());
            self.buf.resize((dims.0 * dims.1 * 4) as usize, 0);

            let paint = match l.style {
                1 => editor::pulse,
                2 => frost,
                3 => apex,
                _ => render,
            };
            paint(
                &mut self.buf,
                dims,
                l.speed(speed, kind),
                &gear,
                self.rpm,
                nos,
                self.boost,
                l.unit(kind).0,
                &l.palette(),
                show,
            );

            let enabled = l.tracking;
            let spin = enabled
                && show.road()
                && veh != 0
                && gas > 0.05
                && speed.abs() < 16.67
                && crate::telemetry::wheelspin(base, car, veh) == Some(true);
            let blink = self.slip.step(spin, dt.min(0.05));
            if enabled && (blink || l.edit && l.focus == 6) {
                tracking_icon(&mut self.buf, dims, l);
            }
            self.size = (sw, sh);
            self.last = Some(now);
            self.previous = Some(l);
        }

        if l.edit {
            let (w, h) = if changed {
                editor::compose(&mut self.composite, &self.buf, l, sw, sh)
            } else {
                editor::dimensions(sw, sh)
            };
            return Some(Frame {
                x: 0,
                y: 0,
                w,
                h,
                dst_w: sw,
                dst_h: sh,
                rgba: &self.composite,
                changed,
            });
        }
        let (dst_w, dst_h, x, y) = l.rect(sw, sh);
        Some(Frame {
            x,
            y,
            w: dims.0,
            h: dims.1,
            dst_w,
            dst_h,
            rgba: &self.buf,
            changed,
        })
    }
}
#[test]
fn street_preview() {
    let mut buf = vec![0; (W * H * 4) as usize];
    render(
        &mut buf,
        (W, H),
        86,
        "3",
        4250.,
        0.83,
        0.69,
        "KM/H",
        &DEFAULT.palette(),
        Gauges::All,
    );
    std::fs::write("target/preview.rgba", buf).unwrap();
    let b = pressure(0., 1., 0.24);
    assert!(b > 0.6 && b < 0.7 && pressure(b, 0., 0.14) < 0.25);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Layout {
    x: i32,
    y: i32,
    zoom: i32,
    above: bool,
    tracking: bool,
    /// Knots in boats and aircraft, whatever `mph` says.
    knots: bool,
    other: (i32, i32, i32),
    edit: bool,
    hidden: bool,
    style: i32,
    mph: bool,
    focus: i32,
    pointer: Option<(i32, i32)>,
    /// Changed colours by style and slot; `None` is the style's own.
    colors: [[Option<Hsv>; 3]; STYLES.len()],
    /// Slot the colour sliders edit.
    slot: usize,
    /// Which hints the editor shows.
    device: Device,
}
/// What the player last used in the editor.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Device {
    Keyboard,
    Xbox,
    PlayStation,
}
const DEFAULT: Layout = Layout {
    x: 986,
    y: 968,
    zoom: 100,
    above: false,
    tracking: true,
    knots: false,
    other: (500, 500, 100),
    edit: false,
    hidden: false,
    style: 0,
    mph: false,
    focus: 0,
    pointer: None,
    colors: [[None; 3]; STYLES.len()],
    slot: 0,
    device: Device::Keyboard,
};
/// Settings Tab steps through; `Layout::focus` is one of them.
const ROWS: i32 = 13;
static LAYOUT: Mutex<Layout> = Mutex::new(DEFAULT);
pub(crate) fn layout() -> Layout {
    *LAYOUT.lock().unwrap_or_else(|e| e.into_inner())
}
impl Layout {
    fn select(&mut self, back: bool) {
        self.focus = (self.focus + if back { ROWS - 1 } else { 1 }) % ROWS;
    }
    fn position(&mut self, above: bool) {
        if above != self.above {
            let old = (self.x, self.y, self.zoom);
            (self.x, self.y, self.zoom) = self.other;
            self.other = old;
            self.above = above;
        }
    }
    fn adjust(&mut self, dir: i32, fine: bool) {
        if dir == 0 {
            return;
        }
        let delta = dir * if fine { 1 } else { 5 };
        match self.focus {
            0 => self.style = (self.style + dir).rem_euclid(STYLES.len() as i32),
            1 => self.mph = dir > 0,
            2 => self.zoom = (self.zoom + delta).clamp(50, 200),
            3 => self.x = (self.x + delta).clamp(0, 1000),
            5 => self.position(dir > 0),
            6 => self.tracking = dir > 0,
            4 => self.y = (self.y + delta).clamp(0, 1000),
            7 => self.knots = dir > 0,
            8 => self.slot = (self.slot as i32 + dir).rem_euclid(SLOTS.len() as i32) as usize,
            9..=11 => {
                let (h, s, v) = self.color();
                self.set_color(match self.focus {
                    9 => ((h + delta).rem_euclid(360), s, v),
                    10 => (h, s + delta, v),
                    _ => (h, s, v + delta),
                });
            }
            12 => self.reset_colors(),
            _ => {}
        }
    }

    fn palette(self) -> Palette {
        Palette::new(self.style as usize, self.colors[self.style as usize])
    }
    /// The colour the sliders edit.
    fn color(self) -> Hsv {
        let style = self.style as usize;
        self.colors[style][self.slot].unwrap_or_else(|| {
            let [h, s, v] = to_hsv(COLORS[style][self.slot]);
            (
                h.round() as i32 % 360,
                (s * 100.).round() as i32,
                (v * 100.).round() as i32,
            )
        })
    }
    fn set_color(&mut self, (h, s, v): Hsv) {
        self.colors[self.style as usize][self.slot] =
            Some((h.clamp(0, 359), s.clamp(0, 100), v.clamp(DARKEST, 100)));
    }
    /// Gives the current style its own colours back.
    fn reset_colors(&mut self) {
        self.colors[self.style as usize] = [None; 3];
    }

    fn width(self) -> u32 {
        if self.style == 3 { 340 } else { W }
    }
    fn height(self) -> u32 {
        if self.style == 1 { 204 } else { H }
    }
    /// Label of the unit shown in a vehicle type, and its value for 1 m/s.
    fn unit(self, kind: Option<u32>) -> (&'static str, f32) {
        if self.knots && sails_or_flies(kind) {
            ("KTS", 3600. / 1852.)
        } else if self.mph {
            ("MPH", 2.2369363)
        } else {
            ("KM/H", 3.6)
        }
    }
    fn speed(self, v: f32, kind: Option<u32>) -> u32 {
        (v.abs() * self.unit(kind).1).round() as u32
    }

    pub(crate) fn rect(self, sw: u32, sh: u32) -> (u32, u32, u32, u32) {
        if self.above {
            // Default minimap in a 1440p frame: centre 232px from left, top 257px from bottom.
            let u = sh as f32 / 1440.;
            let scale = (350. / self.width() as f32).min(150. / self.height() as f32)
                * self.zoom as f32
                / 100.;
            let w = (self.width() as f32 * scale * u).round().min(sw as f32) as u32;
            let h = (self.height() as f32 * scale * u).round().min(sh as f32) as u32;
            let x = (232. + (self.x - 500) as f32 * 0.4) * u - w as f32 / 2.;
            let y = sh as f32 - (281. - (self.y - 500) as f32 * 0.4) * u - h as f32;
            return (
                w,
                h,
                x.round().clamp(0., (sw - w) as f32) as u32,
                y.round().clamp(0., (sh - h) as f32) as u32,
            );
        }
        let k = (sh as f32 / 1440. * self.zoom as f32 / 100.).min(sw as f32 / self.width() as f32);
        let w = ((self.width() as f32 * k).round() as u32).min(sw);
        let h = ((self.height() as f32 * k).round() as u32).min(sh);
        (
            w,
            h,
            (sw - w) * self.x as u32 / 1000,
            (sh - h) * self.y as u32 / 1000,
        )
    }
    fn parse(s: &str) -> Self {
        let mut l = DEFAULT;
        let mut above = false;
        for line in s.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key.trim() {
                    "style" => {
                        l.style = match value.trim() {
                            "SRPulse" | "BG_Pulse" => 1,
                            "SRFrost" | "BG_Frost" => 2,
                            "BG_Apex" => 3,
                            _ => 0,
                        }
                    }
                    "tracking_control_icon" => l.tracking = value.trim() != "off",
                    "knots_boats_aircraft" => l.knots = value.trim() == "on",
                    "position" => above = value.trim() == "Above Map",
                    "units" => l.mph = value.trim() == "MPH",
                    key => {
                        if let Some((style, slot)) = color_key(key) {
                            l.colors[style][slot] = parse_hsv(value);
                        }
                    }
                }
            }
            if let Some((key, val)) = line.split_once('=')
                && let Ok(v) = val.trim().parse::<i32>()
            {
                match key.trim() {
                    "x" => l.x = v.clamp(0, 1000),
                    "y" => l.y = v.clamp(0, 1000),
                    "map_x" => l.other.0 = v.clamp(0, 1000),
                    "map_y" => l.other.1 = v.clamp(0, 1000),
                    "map_scale" => l.other.2 = v.clamp(50, 200),
                    "scale" => l.zoom = v.clamp(50, 200),
                    _ => {}
                }
            }
        }
        l.position(above);
        l
    }
    fn encode(self) -> String {
        let mut l = self;
        l.position(false);
        let mut out = format!(
            "x={}\ny={}\nscale={}\nmap_x={}\nmap_y={}\nmap_scale={}\nposition={}\nstyle={}\nunits={}\ntracking_control_icon={}\nknots_boats_aircraft={}\n",
            l.x,
            l.y,
            l.zoom,
            l.other.0,
            l.other.1,
            l.other.2,
            if self.above { "Above Map" } else { "Standard" },
            STYLES[self.style as usize],
            if self.mph { "MPH" } else { "KM/H" },
            if self.tracking { "on" } else { "off" },
            if self.knots { "on" } else { "off" }
        );
        for (style, colors) in STYLES.iter().zip(self.colors) {
            for (slot, color) in SLOTS.iter().zip(colors) {
                if let Some((h, s, v)) = color {
                    out += &format!("color_{style}_{slot}={h} {s} {v}\n");
                }
            }
        }
        out
    }
}
/// Style and slot of a `color_<style>_<slot>` setting.
fn color_key(key: &str) -> Option<(usize, usize)> {
    let (style, slot) = key.strip_prefix("color_")?.rsplit_once('_')?;
    Some((
        STYLES.iter().position(|s| *s == style)?,
        SLOTS.iter().position(|s| *s == slot)?,
    ))
}
fn parse_hsv(value: &str) -> Option<Hsv> {
    let mut parts = value.split_whitespace().map(|v| v.parse::<i32>().ok());
    let (h, s, v) = (parts.next()??, parts.next()??, parts.next()??);
    parts
        .next()
        .is_none()
        .then(|| (h.clamp(0, 359), s.clamp(0, 100), v.clamp(DARKEST, 100)))
}
/// Repeats a held direction.
struct Repeat {
    held: i32,
    next: Instant,
}
impl Repeat {
    fn step(&mut self, dir: i32, now: Instant) -> bool {
        let fresh = dir != self.held;
        self.held = dir;
        if dir == 0 || !fresh && now < self.next {
            return false;
        }
        self.next = now + std::time::Duration::from_millis(if fresh { 350 } else { 130 });
        true
    }
}
#[test]
fn held_direction_repeats() {
    let start = Instant::now();
    let mut r = Repeat {
        held: 0,
        next: start,
    };
    let steps = |r: &mut Repeat, dir: i32, from: u64, to: u64| {
        (from..to)
            .step_by(10)
            .filter(|ms| r.step(dir, start + std::time::Duration::from_millis(*ms)))
            .count()
    };
    assert_eq!(steps(&mut r, 1, 0, 340), 1);
    assert_eq!(steps(&mut r, 1, 340, 620), 3);
    assert_eq!(steps(&mut r, -1, 620, 630), 1);
    assert_eq!(steps(&mut r, 0, 630, 900), 0);
}
#[cfg(windows)]
pub(crate) fn controls(dir: &std::path::Path) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(p: *mut [i32; 2]) -> i32;
        fn ScreenToClient(window: *mut std::ffi::c_void, p: *mut [i32; 2]) -> i32;
        fn GetClientRect(window: *mut std::ffi::c_void, r: *mut [i32; 4]) -> i32;
        fn GetAsyncKeyState(key: i32) -> i16;
        fn GetForegroundWindow() -> *mut std::ffi::c_void;
        fn GetWindowThreadProcessId(window: *mut std::ffi::c_void, pid: *mut u32) -> u32;
    }
    use crate::win::input;
    let path = dir.join("bgstreesracingspeedo.ini");
    let mut cur = Layout::parse(&std::fs::read_to_string(&path).unwrap_or_default());
    let mut prev = [false; 7];
    let mut held = (0, 0);
    let mut drag = None;
    let mut next = Instant::now();
    let mut pad_before = 0;
    let mut rows = Repeat { held: 0, next };
    let mut maintain = Instant::now();
    loop {
        let now = Instant::now();
        if now >= maintain {
            unsafe { crate::win::d3d12_overlay::maintain() };
            maintain = now + std::time::Duration::from_secs(1);
        }
        let mut pid = 0;
        unsafe {
            GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        }
        let key = |k| pid == std::process::id() && unsafe { GetAsyncKeyState(k) } < 0;
        // The game ignores W while the editor is open.
        W_DOWN.store(!cur.edit && key(0x57), Ordering::Relaxed);
        let keys = [
            key(0x75),
            key(0x78) && key(0x10),
            key(0x24),
            key(0x10),
            key(0x09),
            key(0x55),
            key(1),
        ];
        let pad = if pid == std::process::id() {
            input::pad()
        } else {
            input::Pad::default()
        };
        let held_on_pad = |buttons: u32| pad.bits & buttons != 0;
        let pressed_on_pad = |button: u32| pad.bits & !pad_before & button != 0;
        let shortcut = pad.bits & input::OPEN == input::OPEN && pressed_on_pad(input::OPEN);
        if keys[0] && !prev[0] || shortcut || cur.edit && pressed_on_pad(input::B) {
            cur.edit = !cur.edit;
            cur.hidden = false;
            cur.focus = 0;
            cur.slot = 0;
            cur.pointer = None;
            drag = None;
            if !cur.edit
                && let Err(e) = std::fs::write(&path, cur.encode())
            {
                crate::log(&format!("bgstreesracingspeedo save failed {e}"));
            }
        }
        if keys[1] && !prev[1] && !cur.edit {
            cur.hidden = !cur.hidden;
            crate::log(if cur.hidden {
                "bgstreesracingspeedo off"
            } else {
                "bgstreesracingspeedo on"
            });
        }
        if cur.edit {
            if keys[2] && !prev[2] {
                cur = Layout {
                    edit: true,
                    ..DEFAULT
                };
            }

            if keys[4] && !prev[4] {
                cur.select(keys[3]);
                drag = None;
            }
            if keys[5] && !prev[5] {
                cur.focus = 1;
                cur.mph = !cur.mph;
            }
            cur.pointer = None;
            if pid == std::process::id() {
                unsafe {
                    let hwnd = GetForegroundWindow();
                    let mut p = [0; 2];
                    let mut r = [0; 4];
                    if GetClientRect(hwnd, &mut r) != 0
                        && r[2] > 0
                        && r[3] > 0
                        && GetCursorPos(&mut p) != 0
                        && ScreenToClient(hwnd, &mut p) != 0
                    {
                        let (w, h) = editor::dimensions(r[2] as u32, r[3] as u32);
                        cur.pointer = Some((p[0] * w as i32 / r[2], p[1] * h as i32 / r[3]));
                    }
                }
            }
            editor::interact(&mut cur, &mut drag, keys[6], keys[6] && !prev[6]);

            let across = held_on_pad(input::RIGHT) as i32 - held_on_pad(input::LEFT) as i32;
            let down = held_on_pad(input::DOWN) as i32 - held_on_pad(input::UP) as i32;
            if rows.step(down, now) {
                cur.select(down < 0);
                drag = None;
            }
            if pressed_on_pad(input::A) && cur.focus == ROWS - 1 {
                cur.reset_colors();
            }
            let dx = (key(0x27) as i32 - key(0x25) as i32 + across).clamp(-1, 1);
            let dy = if cur.focus == 4 {
                key(0x28) as i32 - key(0x26) as i32
            } else {
                0
            };
            let dz = (key(0xbb) || key(0x6b) || key(0x21)) as i32
                - (key(0xbd) || key(0x6d) || key(0x22)) as i32;
            if pad.bits != 0 {
                cur.device = if pad.playstation {
                    Device::PlayStation
                } else {
                    Device::Xbox
                };
            } else if keys.contains(&true) || (dx, dy, dz) != (0, 0, 0) {
                cur.device = Device::Keyboard;
            }
            let fine = keys[3] || held_on_pad(input::LB);
            let change = ((dx + dy).clamp(-1, 1), dz);
            let fresh = change != held;
            if change != (0, 0) && (fresh || now >= next) {
                if dz != 0 {
                    cur.focus = 2;
                }
                cur.adjust(if dz != 0 { dz } else { change.0 }, fine);
                next = now
                    + std::time::Duration::from_millis(if fresh {
                        260
                    } else if cur.focus == 2 {
                        95
                    } else {
                        32
                    });
            }
            held = change;
        } else {
            held = (0, 0);
            rows.held = 0;
        }
        // Never without a panel on screen, or the controls would seem dead.
        input::block(cur.edit && crate::win::d3d12_overlay::active());
        prev = keys;
        pad_before = pad.bits;
        *LAYOUT.lock().unwrap_or_else(|e| e.into_inner()) = cur;
        std::thread::sleep(std::time::Duration::from_millis(12));
    }
}
#[test]
fn placement() {
    for x in [0, 500, 1000] {
        for y in [0, 500, 1000] {
            for zoom in [50, 100, 200] {
                let l = Layout {
                    x,
                    y,
                    zoom,
                    ..DEFAULT
                };
                assert_eq!(Layout::parse(&l.encode()), l);
                for (sw, sh) in [(1280, 720), (2560, 1440), (3840, 2160), (3440, 1440)] {
                    let (w, h, left, top) = l.rect(sw, sh);
                    assert!(w + left <= sw && h + top <= sh);
                }
            }
        }
    }
}

const BLUE: Rgb = [0.58, 0.86, 1.];
fn frost(
    buf: &mut [u8],
    dims: (u32, u32),
    speed: u32,
    gear: &str,
    rpm: f32,
    nos: f32,
    boost: f32,
    unit: &str,
    pal: &Palette,
    show: Gauges,
) {
    buf.fill(0);
    let c = &mut Canvas::new(buf, dims.0 as i32, dims.1 as i32);
    c.scale = dims.0 as f32 / W as f32;
    let p = (298., 155.);
    // Colours beside the main and accent ones follow them.
    let plate = pal.near_main([0.39, 0.76, 1.]);
    let digits = ink_on(plate, pal.near_main([0.025, 0.13, 0.36]));
    if show.rpm() {
        c.disc(p, 151., |c, x, y, _, _, d| {
            c.over(x, y, INK, 0.26 * ((150. - d) / 32.).clamp(0., 1.))
        });
        for i in 0..=20 {
            let a = 150. + 12. * i as f32;
            let col = if i >= 16 { pal.accent } else { pal.main };
            let start = if i % 2 == 0 { 124. } else { 136. };
            spoke(c, p, a, start - 2., 149., 4.4, col, 0.12);
            spoke(
                c,
                p,
                a,
                start,
                147.,
                if i % 2 == 0 { 2.1 } else { 1.25 },
                col,
                1.,
            );
            if i % 2 == 0 {
                let (s, t) = a.to_radians().sin_cos();
                let x = p.0 + 104. * t;
                let y = p.1 + 104. * s - 10.;
                let n = (i / 2).to_string();
                c.text(&[(&n, INK)], x + 1., y + 1.6, 1.4, 0.);
                c.text(&[(&n, col)], x, y, 1.4, 0.);
            }
        }
        c.text(&[("RPM", pal.main)], 298., 78., 1., 0.);
        c.text(&[("x1000", pal.detail)], 298., 95., 0.72, 0.);
        let a = 150. + rpm * 0.024;
        for i in 1..=6 {
            spoke(c, p, a, 0., 134., i as f32 * 1.55, pal.accent, 0.085);
        }
        needle(c, p, a, 134., 3.7, pal.near_accent(RED));
        spoke(
            c,
            p,
            a,
            12.,
            131.,
            1.1,
            pal.near_accent([1., 0.55, 0.28]),
            1.,
        );
        c.disc(p, 13., |c, x, y, _, _, d| {
            c.over(x, y, pal.accent, (1.5 - (d - 11.).abs()).clamp(0., 1.))
        });
    } else {
        c.rrect((210., 227.), (386., 328.), 14., INK, 0.36, None);
    }
    if show.road() {
        c.text(&[(gear, pal.accent)], 298., 192., 1.95, 0.);
    }
    for i in 1..=5 {
        let q = i as f32 * 1.3;
        c.rrect(
            (222. - q, 239. - q),
            (374. + q, 291. + q),
            8. + q,
            pal.main,
            0.085,
            None,
        );
    }
    c.rrect((222., 239.), (374., 291.), 8., plate, 0.97, None);
    c.rrect((223., 240.), (373., 290.), 7., pal.detail, 0.45, Some(1.));
    c.text(&[(&speed.to_string(), digits)], 298., 247., 2.55, 0.);
    c.text(&[(unit, pal.main)], 298., 303., 1.13, 0.);
    if !show.road() {
        return;
    }
    for (y, label, value) in [(116., "BOOST", boost), (257., "N2O", nos)] {
        let q = (72., y);
        c.disc(q, 58., |c, x, y, _, _, d| {
            c.over(x, y, INK, 0.36 * ((58. - d) / 13.).clamp(0., 1.))
        });
        c.ring(q, 46., 56., None, |c, x, y, dx, dy, d| {
            let t = (dy.atan2(dx).to_degrees() - 153.).rem_euclid(360.);
            if t <= 234. {
                let col = if t < 25. {
                    pal.accent
                } else if t < 234. * value {
                    pal.detail
                } else {
                    pal.main
                };
                let edge = (3.35 - (d - 51.).abs()).clamp(0., 1.);
                c.over(
                    x,
                    y,
                    col,
                    edge * if t < 234. * value || t < 25. {
                        1.
                    } else {
                        0.56
                    },
                );
            }
        });
        needle(c, q, 153. + 234. * value, 47., 2.1, pal.near_accent(RED));
        if label == "BOOST" {
            boost_face(c, q, pal.detail);
        } else {
            nitro_icon(c, q.0, q.1 - 28., pal);
        }
        c.text(
            &[(label, pal.detail)],
            72.,
            y + if label == "BOOST" { 37. } else { 31. },
            if label == "BOOST" { 0.98 } else { 1.1 },
            0.,
        );
    }
}
#[test]
fn frost_and_scale() {
    let old = Layout::parse("style=SRPulse");
    assert_eq!(old.style, 1);
    for style in 0..STYLES.len() as i32 {
        let l = Layout { style, ..DEFAULT };
        assert_eq!(Layout::parse(&l.encode()), l);
        for w in [180, 480, 720, 960] {
            let h = w * l.height() / l.width();
            let mut b = vec![0; (w * h * 4) as usize];
            let paint = match style {
                1 => editor::pulse,
                2 => frost,
                3 => apex,
                _ => render,
            };
            paint(
                &mut b,
                (w, h),
                118,
                "4",
                4530.,
                0.84,
                0.65,
                "KM/H",
                &l.palette(),
                Gauges::All,
            );
            assert!(b.chunks_exact(4).any(|p| p[3] > 200));
            if w == 480 {
                for px in b.chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
                std::fs::write(format!("target/style{style}.bgra"), b).unwrap();
            }
        }
    }
}

// Draw after the needle so the turbo remains legible at half boost.
fn boost_face(c: &mut Canvas, (x, y): Point, col: Rgb) {
    for (dx, label) in [(-32., "0"), (32., "1")] {
        c.text(&[(label, INK)], x + dx + 0.9, y + 22., 0.96, 0.);
        c.text(&[(label, col)], x + dx, y + 21., 0.96, 0.);
    }
    turbo_icon(c, x, y - 28., col);
}
fn turbo_icon(c: &mut Canvas, x: f32, y: f32, col: Rgb) {
    let p = (x, y);
    c.disc(p, 10., |c, i, j, _, _, d| {
        c.over(i, j, INK, 0.86 * (10. - d).clamp(0., 1.))
    });
    c.ring(p, 6., 10., None, |c, i, j, _, _, d| {
        c.over(i, j, col, (1.6 - (d - 8.).abs()).clamp(0., 1.))
    });
    for (a, b, d, e) in [
        (-13., -9., 0., -7.),
        (-13., -5., -6., -3.),
        (0., 7., 13., 9.),
        (6., 3., 13., 5.),
    ] {
        c.rrect((x + a, y + b), (x + d, y + e), 0.6, col, 1., None);
    }
    for i in 0..6 {
        let a = (i as f32 * 60.).to_radians();
        let pt = |r: f32, t: f32| (x + r * (a + t).cos(), y + r * (a + t).sin());
        c.polygon(
            &[pt(1., 0.), pt(5.3, 0.18), pt(4.6, 0.68), pt(1., 0.72)],
            col,
        );
    }
    c.disc(p, 2., |c, i, j, _, _, d| {
        c.over(i, j, col, (2. - d).clamp(0., 1.))
    });
}

fn nitro_icon(c: &mut Canvas, x: f32, y: f32, pal: &Palette) {
    let blue = pal.near_main([0.53, 0.83, 1.]);
    let cap = pal.near_main(BLUE);
    c.rrect(
        (x - 6.7, y - 9.),
        (x + 6.7, y + 14.),
        5.,
        INK,
        0.48,
        Some(1.),
    );
    c.rrect((x - 2., y - 13.), (x + 2., y - 6.), 1., blue, 0.82, None);
    c.rrect((x - 3., y - 14.), (x + 3., y - 11.5), 0.9, cap, 0.82, None);
    c.rrect((x - 5.5, y - 8.), (x + 5.5, y + 13.), 5., blue, 0.82, None);
    c.rrect(
        (x - 5.5, y + 10.),
        (x + 5.5, y + 13.),
        1.5,
        blue,
        0.65,
        None,
    );
    c.rrect(
        (x - 4.4, y - 4.),
        (x - 3.2, y + 10.),
        0.6,
        WHITE,
        0.42,
        None,
    );
    c.polygon(
        &[
            (x + 1.6, y - 4.),
            (x - 3.2, y + 3.4),
            (x, y + 3.4),
            (x - 1.1, y + 9.),
            (x + 3.5, y + 1.),
            (x + 0.6, y + 1.),
        ],
        INK,
    );
}

const AQUA: Rgb = [0.35, 0.98, 0.94];
fn apex(
    buf: &mut [u8],
    dims: (u32, u32),
    speed: u32,
    gear: &str,
    rpm: f32,
    nos: f32,
    boost: f32,
    unit: &str,
    pal: &Palette,
    show: Gauges,
) {
    buf.fill(0);
    let c = &mut Canvas::new(buf, dims.0 as i32, dims.1 as i32);
    c.scale = dims.0 as f32 / 340.;
    let p = (170., 170.);
    let rev = rpm.clamp(0., 10000.) * 0.0256;
    c.disc(p, 168., |c, x, y, _, _, d| {
        c.over(x, y, [0.024, 0.036, 0.044], (168. - d).clamp(0., 1.) * 0.9);
    });
    c.ring(p, 111., 168., None, |c, x, y, dx, dy, d| {
        let t = (dy.atan2(dx).to_degrees() - 142.).rem_euclid(360.);
        if t <= 256. {
            if show.rpm() && d >= 114. && d <= 155. {
                let col = if t > 195. { pal.accent } else { pal.main };
                let alpha = if t < rev {
                    0.33 + 0.18 * (d - 114.) / 41.
                } else {
                    0.045
                };
                c.over(x, y, col, alpha);
            }
            if d >= 159. && d <= 165. && (t % 4.5) < 2.35 {
                c.over(x, y, pal.detail, 0.76);
            }
            if show.rpm() && d <= 114. && d >= 111. && t > 195. && t % 4.5 < 2.6 {
                c.over(x, y, pal.accent, 0.98);
            }
        } else if d > 159. && d < 164. {
            c.over(x, y, pal.detail, 0.68);
        }
    });
    if show.rpm() {
        for i in 0..=40 {
            let a = 142. + 6.4 * i as f32;
            if i % 4 == 0 {
                let (s, t) = a.to_radians().sin_cos();
                c.text(
                    &[(&(i / 4).to_string(), pal.detail)],
                    170. + 134. * t,
                    163. + 134. * s,
                    1.02,
                    0.,
                );
            } else {
                spoke(
                    c,
                    p,
                    a,
                    if i % 2 == 0 { 128. } else { 133. },
                    142.,
                    1.,
                    pal.detail,
                    0.93,
                );
            }
        }
        spoke(
            c,
            p,
            142. + rev,
            114.,
            155.,
            1.7,
            if rev >= 195. { pal.accent } else { pal.main },
            1.,
        );
    }
    if show.road() {
        // Upper boost arc and its fixed scale.
        c.ring(p, 84., 100., None, |c, x, y, dx, dy, d| {
            let a = dx.atan2(-dy).to_degrees() + 45.;
            if (0.0..=90.).contains(&a) {
                if (d - 95.).abs() < 3.8 {
                    c.over(
                        x,
                        y,
                        if a <= 90. * boost {
                            pal.main
                        } else {
                            pal.detail
                        },
                        if a <= 90. * boost { 1. } else { 0.2 },
                    );
                }
                if (d - 87.).abs() < 1. {
                    c.over(x, y, pal.detail, 0.95);
                }
            }
        });
        turbo_icon(c, 170., 104., pal.detail);
        c.text(&[("0", pal.detail)], 101., 113., 0.76, 0.);
        c.text(&[("1", pal.detail)], 239., 113., 0.76, 0.);
    }
    // Chamfered digital segments.
    for (i, b) in format!("{:03}", speed.min(999)).bytes().enumerate() {
        let mask = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111][(b - 48) as usize];
        let x = 170. + (i as f32 - 1.) * 53.;
        for (j, (u, v)) in [
            (0., -27.),
            (18., -13.5),
            (18., 13.5),
            (0., 27.),
            (-18., 13.5),
            (-18., -13.5),
            (0., 0.),
        ]
        .into_iter()
        .enumerate()
        {
            let vertical = u != 0.;
            let len = if vertical { 13. } else { 17.4 };
            let pt = |a: f32, b: f32| {
                if vertical {
                    (x + u + b, 163. + v + a)
                } else {
                    (x + u + a, 163. + v + b)
                }
            };
            c.polygon_alpha(
                &[
                    pt(-len, 0.),
                    pt(-len + 4.4, -4.4),
                    pt(len - 4.4, -4.4),
                    pt(len, 0.),
                    pt(len - 4.4, 4.4),
                    pt(-len + 4.4, 4.4),
                ],
                pal.detail,
                if mask & (1 << j) != 0 { 1. } else { 0.095 },
            );
        }
    }
    c.text(&[(unit, pal.main)], 170., 204., 1.04, 0.);
    if !show.road() {
        return;
    }
    nitro_icon(c, 125., 235., pal);
    for i in 0..12 {
        let x = 138. + 8.15 * i as f32;
        c.rrect(
            (x, 230.),
            (x + 6.4, 241.),
            1.4,
            pal.near_main(BLUE),
            if nos * 12. > i as f32 { 1. } else { 0.19 },
            None,
        );
    }
    let panel = [
        (69., 277.),
        (101., 251.),
        (239., 251.),
        (271., 277.),
        (244., 300.),
        (207., 316.),
        (170., 321.),
        (133., 316.),
        (96., 300.),
    ];
    c.polygon_alpha(&panel, pal.main, 0.76);
    c.rrect((107., 252.), (233., 254.), 1., pal.detail, 0.68, None);
    c.text(&[(gear, ink_on(pal.main, INK))], 170., 264., 3.02, 0.);
    if rpm >= 7600. {
        c.polygon(&[(207., 291.), (217., 273.), (227., 291.)], pal.accent);
    }
}

#[test]
fn map_anchor() {
    for style in 0..4 {
        let mut l = Layout { style, ..DEFAULT };
        l.position(true);
        for (sw, sh) in [
            (1280, 720),
            (1920, 1080),
            (2560, 1440),
            (3440, 1440),
            (3840, 2160),
        ] {
            let (w, h, x, y) = l.rect(sw, sh);
            let u = sh as f32 / 1440.;
            assert!((x as f32 + w as f32 * 0.5 - 232. * u).abs() <= 1.);
            assert!(((sh - y - h) as f32 - 281. * u).abs() <= 1.);
            assert!(w as f32 <= 350. * u + 1. && h as f32 <= 150. * u + 1.);
        }
        l.zoom = 120;
        l.x = 485;
        assert_eq!(Layout::parse(&l.encode()), l);
        l.position(false);
        assert_eq!(
            l.rect(2560, 1440),
            Layout { style, ..DEFAULT }.rect(2560, 1440)
        );
    }
}

// A short neutral interval may separate consecutive forward gears.
#[derive(Default)]
struct ShiftDip {
    gear: u8,
    gap: f32,
    remaining: f32,
    low: f32,
}
fn shift_pressure(old: f32, target: f32, gas: f32, dt: f32) -> f32 {
    if target < gas && old > target {
        target + (old - target) * (-dt / 0.024).exp()
    } else {
        pressure(old, target, dt)
    }
}
impl ShiftDip {
    fn target(&mut self, gear: &str, rpm: f32, gas: f32, dt: f32) -> f32 {
        if let Ok(g) = gear.parse::<u8>() {
            if self.gear > 0 && g > self.gear && gas > 0.05 {
                self.remaining = 0.32;
                self.low = rpm;
            }
            self.gear = g;
            self.gap = 0.;
        } else {
            self.gap += dt;
            if gear == "R" || self.gap > 0.35 {
                *self = Self::default();
            }
        }
        if gas <= 0.01 {
            self.remaining = 0.;
        }
        if self.remaining <= 0. {
            return gas;
        }
        self.low = self.low.min(rpm);
        let elapsed = 0.32 - self.remaining;
        let recovery = if elapsed < 0.09 {
            0.
        } else {
            ((elapsed - 0.09) / 0.23 + (rpm - self.low) / 650.).clamp(0., 1.)
        };
        self.remaining -= dt;
        gas * (9.0 / 16.0 + 7.0 / 16.0 * recovery)
    }
}
#[test]
fn shift_dip_recovers_with_revs() {
    for fps in [30, 60, 120] {
        let mut s = ShiftDip::default();
        let dt = 1. / fps as f32;
        assert_eq!(s.target("2", 6200., 1., dt), 1.);
        s.target("N", 5400., 1., dt);
        let mut b = 1.;
        for _ in 0..fps / 10 {
            b = shift_pressure(b, s.target("3", 4200., 1., dt), 1., dt);
        }
        assert!((0.562..0.575).contains(&b));
        assert_eq!(shift_pressure(b, 0., 0., dt), pressure(b, 0., dt));
        assert_eq!(s.target("3", 4900., 1., dt), 1.);
        for _ in 0..fps {
            b = shift_pressure(b, s.target("3", 5500., 1., dt), 1., dt);
        }
        assert!(b > 0.99);
        assert_eq!(s.target("2", 6800., 1., dt), 1.);
        s.target("3", 4500., 1., dt);
        assert_eq!(s.target("3", 4700., 0., dt), 0.);
    }
}

#[derive(Default)]
struct SlipLight {
    qualified: f32,
    hold: f32,
    phase: f32,
}
impl SlipLight {
    fn step(&mut self, spin: bool, dt: f32) -> bool {
        self.qualified = if spin { self.qualified + dt } else { 0. };
        if self.qualified >= 0.03 {
            self.hold = 0.52;
        } else {
            self.hold = (self.hold - dt).max(0.);
        }
        if self.hold <= 0. {
            self.phase = 0.;
            return false;
        }
        let lit = self.phase < 0.125;
        self.phase = (self.phase + dt) % 0.25;
        lit
    }
}
fn tracking_icon(buf: &mut [u8], dims: (u32, u32), layout: Layout) {
    let c = &mut Canvas::new(buf, dims.0 as i32, dims.1 as i32);
    let (cx, top, k) = match layout.style {
        1 => (326., 110., 0.88),
        3 => (102., 223., 0.72),
        _ => (240., 193., 1.),
    };
    c.scale = dims.0 as f32 / layout.width() as f32 * k;
    let gold = [1., 0.76, 0.08];
    let (x, y) = (cx / k, top / k);
    for (col, pad, opacity) in [(INK, 1.3, 0.88), (gold, 0.6, 0.32), (gold, 0., 1.)] {
        let mut line = |a: f32, b: f32, u: f32, v: f32| {
            let len = (u - a).hypot(v - b);
            spoke(
                c,
                (x + a, y + b),
                (v - b).atan2(u - a).to_degrees(),
                -0.8,
                len + 0.8,
                1.55 + pad,
                col,
                opacity,
            );
        };
        for sign in [-1., 1.] {
            line(sign * 6., 1., sign * 10., 7.);
            line(sign * 13., 7., sign * 10., 7.);
            line(sign * 10., 7., sign * 10., 17.);
            line(sign * 6., 10., sign * 9., 10.);
            line(sign * 9., 15., sign * 9., 18.);
        }
        line(-6., 1., 6., 1.);
        line(-10., 7., 10., 7.);
        line(-10., 14., 10., 14.);
        for a in [-8., 8.] {
            let mut last = (a, 22.);
            for i in 1..=14 {
                let f = i as f32 / 14.;
                let pt = (a + 3.3 * (f * std::f32::consts::TAU).sin(), 22. + 11. * f);
                line(last.0, last.1, pt.0, pt.1);
                last = pt;
            }
        }
    }
}
#[test]
fn launch_flash() {
    let mut light = SlipLight::default();
    assert!(!light.step(false, 0.02));
    let frames: Vec<_> = (0..60).map(|i| light.step(i < 6, 0.02)).collect();
    assert!(frames[2] && !frames[10] && frames[15] && !frames[59]);
    let mut b = vec![0; (W * H * 4) as usize];
    render(
        &mut b,
        (W, H),
        19,
        "1",
        3600.,
        0.6,
        0.7,
        "KM/H",
        &DEFAULT.palette(),
        Gauges::All,
    );
    tracking_icon(&mut b, (W, H), DEFAULT);
    for p in b.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    std::fs::write("target/traction.bgra", b).unwrap();
}

#[test]
fn wheelspin_indicator_all_styles() {
    for style in 0..STYLES.len() as i32 {
        let l = Layout { style, ..DEFAULT };
        let dims = (l.width(), l.height());
        let mut b = vec![0; (dims.0 * dims.1 * 4) as usize];
        let paint = match style {
            1 => editor::pulse,
            2 => frost,
            3 => apex,
            _ => render,
        };
        paint(
            &mut b,
            dims,
            19,
            "1",
            3600.,
            0.6,
            0.7,
            "KM/H",
            &l.palette(),
            Gauges::All,
        );
        let before = b.clone();
        tracking_icon(&mut b, dims, l);
        let changed = b
            .chunks_exact(4)
            .zip(before.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed > 100 && changed < 1500);
        for p in b.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        std::fs::write(format!("target/slip{style}.bgra"), b).unwrap();
    }
}

#[test]
fn colors_round_trip() {
    for h in (0..360).step_by(7) {
        for (s, v) in [(100, 100), (40, 100), (75, 60), (3, DARKEST)] {
            let [a, b, c] = to_hsv(rgb((h, s, v)));
            assert!((a - h as f32).abs() < 0.1 || s == 0);
            assert!((b * 100. - s as f32).abs() < 0.1 && (c * 100. - v as f32).abs() < 0.1);
        }
    }
    let mut l = DEFAULT;
    assert!(!l.encode().contains("color_"));
    for style in 0..STYLES.len() {
        for slot in 0..SLOTS.len() {
            l.colors[style][slot] = Some((30 * style as i32 + slot as i32, 80, 90));
        }
    }
    assert_eq!(Layout::parse(&l.encode()), l);

    let l = Layout::parse(
        "color_BG_Apex_main=999 -5 0\ncolor_BG_Apex_accent=red\ncolor_BG_Apex_detail=1 2 3 4\ncolor_BG_Nope_main=1 2 30\n",
    );
    assert_eq!(l.colors[3], [Some((359, 0, DARKEST)), None, None]);
    assert_eq!(l.colors[..3], DEFAULT.colors[..3]);
}

#[test]
fn colors_reach_every_style() {
    for style in 0..STYLES.len() as i32 {
        let mut l = Layout { style, ..DEFAULT };
        let dims = (l.width(), l.height());
        let draw = |l: Layout| {
            let mut b = vec![0; (dims.0 * dims.1 * 4) as usize];
            let paint = match style {
                1 => editor::pulse,
                2 => frost,
                3 => apex,
                _ => render,
            };
            paint(
                &mut b,
                dims,
                118,
                "4",
                8530.,
                0.84,
                0.65,
                "KM/H",
                &l.palette(),
                Gauges::All,
            );
            b
        };
        let own = draw(l);
        for slot in 0..SLOTS.len() {
            let mut one = l;
            one.slot = slot;
            one.set_color((285, 90, 90));
            let b = draw(one);
            let changed = b
                .chunks_exact(4)
                .zip(own.chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count();
            assert!(changed > 200, "style {style} slot {slot}: {changed}");
            // Colours change, shapes do not.
            assert!(
                b.chunks_exact(4)
                    .zip(own.chunks_exact(4))
                    .all(|(a, b)| a[3] == b[3])
            );
        }
        for (slot, color) in [(0, (285, 90, 90)), (1, (45, 100, 100)), (2, (320, 25, 100))] {
            l.slot = slot;
            l.set_color(color);
        }
        let mut b = draw(l);
        for p in b.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        std::fs::write(format!("target/color{style}.bgra"), b).unwrap();
        l.reset_colors();
        assert_eq!(draw(l), own);
    }
}

#[test]
fn knots_only_on_water_and_in_the_air() {
    let mut l = DEFAULT;
    assert_eq!(l.unit(Some(9)).0, "KM/H");
    for mph in [false, true] {
        l.mph = mph;
        l.knots = true;
        for kind in [1, 5, 6, 9, 10, 11] {
            assert_eq!(l.unit(Some(kind)).0, "KTS");
            assert_eq!(l.speed(51.4444, Some(kind)), 100);
        }
        for kind in [None, Some(0), Some(2), Some(7), Some(8)] {
            assert_eq!(l.unit(kind).0, if mph { "MPH" } else { "KM/H" });
        }
        assert_eq!(Layout::parse(&l.encode()), l);
    }
    // Settings saved before the option existed.
    assert!(!Layout::parse("units=MPH\n").knots);
}

#[test]
fn gauges_hide_what_a_vehicle_lacks() {
    for style in 0..STYLES.len() as i32 {
        let l = Layout { style, ..DEFAULT };
        let dims = (l.width(), l.height());
        let draw = |show, gear: &str, rpm, nos, boost| {
            let mut b = vec![0; (dims.0 * dims.1 * 4) as usize];
            let paint = match style {
                1 => editor::pulse,
                2 => frost,
                3 => apex,
                _ => render,
            };
            paint(
                &mut b,
                dims,
                118,
                gear,
                rpm,
                nos,
                boost,
                "KM/H",
                &l.palette(),
                show,
            );
            b
        };
        let all = draw(Gauges::All, "4", 4500., 0.8, 0.6);
        let engine = draw(Gauges::Engine, "4", 4500., 0.8, 0.6);
        let speed = draw(Gauges::Speed, "4", 4500., 0.8, 0.6);
        assert!(all != engine && engine != speed);
        assert!(speed.chunks_exact(4).any(|p| p[3] > 200));
        // A hidden gauge leaves no trace of its value.
        assert_eq!(engine, draw(Gauges::Engine, "-", 4500., 0., 0.));
        assert_ne!(engine, draw(Gauges::Engine, "4", 8500., 0.8, 0.6));
        assert_eq!(speed, draw(Gauges::Speed, "-", 8500., 0., 0.));
        for (name, mut b) in [("engine", engine), ("speed", speed)] {
            for p in b.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
            std::fs::write(format!("target/{name}{style}.bgra"), b).unwrap();
        }
    }
}
