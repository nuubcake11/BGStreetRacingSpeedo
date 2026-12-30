use super::*;
pub(super) const LIME: Rgb = [0.78, 1., 0.24];
const MUTED: Rgb = [0.66, 0.72, 0.81];
const PANEL: Rgb = [0.055, 0.073, 0.11];
const TRACK: Rgb = [0.17, 0.21, 0.28];
pub(super) fn pulse(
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
    // The panel shrinks to the gauges it holds.
    let (from, to) = match show {
        Gauges::All => ((2., 2.), (478., 202.)),
        Gauges::Engine => ((2., 2.), (478., 158.)),
        Gauges::Speed => ((2., 50.), (322., 158.)),
    };
    c.rrect(from, to, 20., INK, 0.91, None);
    c.rrect(from, to, 20., pal.detail, 0.19, Some(1.5));
    for i in 0..if show.rpm() { 40 } else { 0 } {
        let x = 19. + 11. * i as f32;
        let col = if i >= 32 { pal.accent } else { pal.main };
        c.polygon_alpha(
            &[(x, 44.), (x + 6., 19.), (x + 14., 19.), (x + 8., 44.)],
            col,
            if rpm > i as f32 * 250. { 1. } else { 0.18 },
        );
    }
    c.text(
        &[(&format!("{:03}", speed.min(999)), pal.detail)],
        118.,
        65.,
        5.25,
        0.12,
    );
    c.text(&[(unit, pal.main)], 261., 120., 1.45, 0.);
    if show.rpm() {
        c.text(
            &[(&format!("{:04} RPM", rpm.round() as u32), MUTED)],
            288.,
            75.,
            1.0,
            0.,
        );
    }
    if !show.road() {
        return;
    }
    c.rrect((352., 61.), (456., 147.), 13., pal.main, 1., None);
    c.text(
        &[(gear, ink_on(pal.main, INK))],
        404.,
        77.,
        if gear.len() > 1 { 3.5 } else { 4. },
        0.,
    );
    for (x, name, value, col) in [(23., "N2O", nos, ICE), (250., "BOOST", boost, pal.main)] {
        // Nitrous stays blue here, apart from the main colour.
        if name == "N2O" {
            nitro_icon(c, x + 3., 174., &Palette::new(1, [None; 3]));
        }
        c.text(
            &[(name, pal.detail)],
            x + if name == "N2O" { 36. } else { 29. },
            168.,
            if name == "BOOST" { 0.84 } else { 0.93 },
            0.,
        );
        c.rrect((x + 69., 170.), (x + 205., 179.), 4., TRACK, 1., None);
        if value > 0.01 {
            c.rrect(
                (x + 69., 170.),
                (x + 69. + 136. * value, 179.),
                (68. * value).min(4.),
                col,
                1.,
                None,
            );
        }
    }
}
pub(super) fn dimensions(sw: u32, sh: u32) -> (u32, u32) {
    (
        (sw as f32 * 900. / sh.max(1) as f32)
            .round()
            .clamp(420., 3200.) as u32,
        900,
    )
}
pub(super) fn compose(out: &mut Vec<u8>, src: &[u8], l: Layout, sw: u32, sh: u32) -> (u32, u32) {
    let (w, h) = dimensions(sw, sh);
    out.resize((w * h * 4) as usize, 0);
    out.fill(0);
    let (dw, dh, x, y) = l.rect(w, h);
    for j in 0..dh {
        let start = (j * dw * 4) as usize;
        let dest = (((y + j) * w + x) * 4) as usize;
        let len = (dw * 4) as usize;
        out[dest..dest + len].copy_from_slice(&src[start..start + len]);
    }
    let c = &mut Canvas::new(out, w as i32, h as i32);
    let accent = match l.style {
        1 => LIME,
        2 => BLUE,
        3 => AQUA,
        _ => ICE,
    };
    c.rrect((24., 24.), (404., 576.), 18., PANEL, 0.985, None);
    c.rrect((24., 24.), (404., 576.), 18., WHITE, 0.17, Some(1.));
    c.rrect((46., 47.), (52., 70.), 3., accent, 1., None);
    c.text(&[("Speedometer", WHITE)], 148., 48., 1.27, 0.);
    let (save, fine) = match l.device {
        Device::Keyboard => ("F6  SAVE", ""),
        Device::Xbox => ("B  SAVE", "LB"),
        // The font has no symbols; the letter stands for Circle.
        Device::PlayStation => ("O  SAVE", "L1"),
    };
    c.text(&[(save, accent)], 333., 52., 0.97, 0.);
    colors(c, l, accent);
    let (left, top) = [
        (35., 84.),
        (35., 140.),
        (35., 198.),
        (35., 258.),
        (35., 318.),
        (35., 376.),
        (35., 432.),
        (35., 485.),
        (427., 84.),
        (427., 138.),
        (427., 198.),
        (427., 258.),
        (427., 322.),
    ][l.focus as usize];
    let end = (left + 358., top + 53.);
    c.rrect((left, top), end, 9., accent, 0.09, None);
    c.rrect((left, top), end, 9., accent, 0.85, Some(1.5));

    c.text(&[("Style", MUTED)], 77., 103., 1., 0.);
    c.text(&[("Units", MUTED)], 77., 159., 1., 0.);
    c.rrect((126., 92.), (382., 128.), 7., TRACK, 1., None);
    c.text(&[(STYLES[l.style as usize], WHITE)], 254., 103., 1., 0.);
    for (x, a) in [(146., -1.), (362., 1.)] {
        c.polygon(
            &[(x - 4. * a, 103.), (x + 4. * a, 110.), (x - 4. * a, 117.)],
            accent,
        );
    }
    for (x, label, on) in [(126., "KM/H", !l.mph), (258., "MPH", l.mph)] {
        c.rrect(
            (x, 148.),
            (x + 124., 184.),
            7.,
            if on { accent } else { TRACK },
            1.,
            None,
        );
        c.text(
            &[(label, if on { INK } else { WHITE })],
            x + 62.,
            159.,
            1.,
            0.,
        );
    }
    for (i, (name, v, ratio)) in [
        ("Scale", format!("{}%", l.zoom), (l.zoom - 50) as f32 / 150.),
        (
            "Position X",
            format!("{:.1}%", l.x as f32 / 10.),
            l.x as f32 / 1000.,
        ),
        (
            "Position Y",
            format!("{:.1}%", l.y as f32 / 10.),
            l.y as f32 / 1000.,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 240. + 60. * i as f32;
        c.text(
            &[(name, WHITE)],
            48. + 6. * name.len() as f32,
            y - 30.,
            1.,
            0.,
        );
        c.text(&[(&v, accent)], 380. - 6. * v.len() as f32, y - 30., 1., 0.);
        let x = 52. + 324. * ratio;
        c.rrect((52., y - 3.), (376., y + 3.), 3., TRACK, 1., None);
        if x > 56. {
            c.rrect((52., y - 3.), (x, y + 3.), 3., accent, 1., None);
        }
        c.rrect((x - 8., y - 8.), (x + 8., y + 8.), 8., WHITE, 1., None);
    }

    c.text(&[("Position", MUTED)], 85., 396., 0.88, 0.);
    for (x, name, on) in [(140., "Standard", !l.above), (264., "Above Map", l.above)] {
        c.rrect(
            (x, 384.),
            (x + 118., 420.),
            7.,
            if on { accent } else { TRACK },
            1.,
            None,
        );
        c.text(
            &[(name, if on { INK } else { WHITE })],
            x + 59.,
            396.,
            0.9,
            0.,
        );
    }

    for (label, middle, y, set) in [
        ("Tracking control icon", 151., 441., l.tracking),
        ("Boat/aircraft knots", 141., 494., l.knots),
    ] {
        c.text(&[(label, WHITE)], middle, y + 11., 0.83, 0.);
        for (x, name, on) in [(268., "OFF", !set), (328., "ON", set)] {
            c.rrect(
                (x, y),
                (x + 54., y + 35.),
                7.,
                if on { accent } else { TRACK },
                1.,
                None,
            );
            c.text(
                &[(name, if on { INK } else { WHITE })],
                x + 27.,
                y + 11.,
                0.9,
                0.,
            );
        }
    }
    let hints = if l.device == Device::Keyboard {
        [
            ("TAB", accent),
            (" Next  ", MUTED),
            ("SHIFT+TAB", accent),
            (" Back  ", MUTED),
            ("L/R", accent),
            (" Adjust", MUTED),
        ]
    } else {
        [
            ("UP/DOWN", accent),
            (" Select  ", MUTED),
            ("L/R", accent),
            (" Adjust  ", MUTED),
            (fine, accent),
            (" Fine", MUTED),
        ]
    };
    c.text(&hints, 214., 550., 0.76, 0.);
    if let Some((x, y)) = l.pointer {
        let (x, y) = (x as f32, y as f32);
        c.rrect((x - 5., y - 5.), (x + 5., y + 5.), 5., INK, 1., None);
        c.rrect((x - 4., y - 4.), (x + 4., y + 4.), 4., WHITE, 1., None);
    }
    (w, h)
}
/// The colour panel, right of the settings so an overlay above the map stays in view.
fn colors(c: &mut Canvas, l: Layout, accent: Rgb) {
    c.rrect((416., 24.), (796., 391.), 18., PANEL, 0.985, None);
    c.rrect((416., 24.), (796., 391.), 18., WHITE, 0.17, Some(1.));
    c.rrect((438., 47.), (444., 70.), 3., accent, 1., None);
    c.text(&[("Colors", WHITE)], 502., 48., 1.27, 0.);
    c.text(&[(STYLES[l.style as usize], accent)], 706., 52., 0.97, 0.);

    c.text(&[("Part", MUTED)], 469., 103., 1., 0.);
    let pal = l.palette();
    for (i, (name, col)) in [
        ("Main", pal.main),
        ("Accent", pal.accent),
        ("Detail", pal.detail),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, on) = (504. + 92. * i as f32, l.slot == i);
        let fill = if on { accent } else { TRACK };
        c.rrect((x, 92.), (x + 86., 128.), 7., fill, 1., None);
        c.rrect((x + 6., 102.), (x + 22., 118.), 8., INK, 1., None);
        c.rrect((x + 8., 104.), (x + 20., 116.), 6., col, 1., None);
        let ink = if on { INK } else { WHITE };
        c.text(&[(name, ink)], x + 53., 104., 0.8, 0.);
    }

    let (h, s, v) = l.color();
    let low = DARKEST as f32 / 100.;
    let (hue, sat, val) = (h as f32, s as f32 / 100., v as f32 / 100.);
    for (i, (name, text, ratio)) in [
        ("Hue", format!("{h}"), hue / 359.),
        ("Saturation", format!("{s}%"), sat),
        ("Brightness", format!("{v}%"), (val - low) / (1. - low)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 180. + 60. * i as f32;
        let label = 440. + 6. * name.len() as f32;
        c.text(&[(name, WHITE)], label, y - 30., 1., 0.);
        let value = 772. - 6. * text.len() as f32;
        c.text(&[(&text, accent)], value, y - 30., 1., 0.);
        // Each track shows what its slider would pick.
        for j in 0..54 {
            let (x, t) = (444. + 6. * j as f32, j as f32 / 53.);
            let col = match i {
                0 => from_hsv(359. * t, 1., 1.),
                1 => from_hsv(hue, t, val),
                _ => from_hsv(hue, sat, low + (1. - low) * t),
            };
            // Overlaps the next segment, which would otherwise leave a seam.
            let end = (x + 7.).min(768.);
            c.rrect((x, y - 4.), (end, y + 4.), 0., col, 1., None);
        }
        let x = 444. + 324. * ratio;
        c.rrect((x - 10., y - 10.), (x + 10., y + 10.), 10., INK, 1., None);
        c.rrect((x - 8., y - 8.), (x + 8., y + 8.), 8., WHITE, 1., None);
    }

    c.rrect((444., 330.), (768., 366.), 7., TRACK, 1., None);
    c.text(&[("Reset colors", WHITE)], 606., 341., 1., 0.);
}
pub(super) fn interact(l: &mut Layout, drag: &mut Option<i32>, down: bool, pressed: bool) {
    if !down {
        *drag = None;
        return;
    }
    let Some((x, y)) = l.pointer else { return };
    if pressed {
        *drag = None;
        if (126..382).contains(&x) {
            if (92..128).contains(&y) {
                l.focus = 0;
                l.adjust(if x < 172 { -1 } else { 1 }, false);
            }
            if (148..184).contains(&y) {
                l.focus = 1;
                l.mph = x >= 254;
            }
        }
        if (268..382).contains(&x) && (441..476).contains(&y) {
            l.focus = 6;
            l.tracking = x >= 325;
        }
        if (268..382).contains(&x) && (494..529).contains(&y) {
            l.focus = 7;
            l.knots = x >= 325;
        }
        if (140..382).contains(&x) && (384..420).contains(&y) {
            l.focus = 5;
            l.position(x >= 261);
        }
        if (40..389).contains(&x) {
            for i in 0..3 {
                if (y - 240 - 60 * i).abs() <= 15 {
                    l.focus = i + 2;
                    *drag = Some(i);
                }
            }
        }
        if (504..774).contains(&x) && (92..128).contains(&y) {
            l.focus = 8;
            l.slot = ((x - 504) / 92) as usize;
        }
        if (432..781).contains(&x) {
            for i in 0..3 {
                if (y - 180 - 60 * i).abs() <= 15 {
                    l.focus = i + 9;
                    *drag = Some(i + 3);
                }
            }
        }
        if (444..768).contains(&x) && (330..366).contains(&y) {
            l.focus = 12;
            l.reset_colors();
        }
    }
    let ratio = (x - 52).clamp(0, 324);
    let shade = (x - 444).clamp(0, 324);
    let (h, s, v) = l.color();
    match *drag {
        Some(0) => l.zoom = 50 + (ratio * 150 + 162) / 324,
        Some(1) => l.x = (ratio * 1000 + 162) / 324,
        Some(2) => l.y = (ratio * 1000 + 162) / 324,
        Some(3) => l.set_color(((shade * 359 + 162) / 324, s, v)),
        Some(4) => l.set_color((h, (shade * 100 + 162) / 324, v)),
        Some(5) => l.set_color((h, s, DARKEST + (shade * (100 - DARKEST) + 162) / 324)),
        _ => {}
    }
}
#[test]
fn editor_settings() {
    let mut l = Layout::parse("x=120\ny=870\nscale=125\n");
    assert_eq!(
        (l.x, l.y, l.zoom, l.style == 1, l.mph),
        (120, 870, 125, false, false)
    );
    assert_eq!(l.speed(27.77778, None), 100);
    let mut drag = None;
    for xy in [(235, 105), (321, 160), (52, 240)] {
        l.pointer = Some(xy);
        interact(&mut l, &mut drag, true, true);
    }
    assert!(l.style == 1 && l.mph);
    assert_eq!(l.speed(27.77778, None), 62);
    assert_eq!(l.zoom, 50);
    l.pointer = Some((490, 240));
    interact(&mut l, &mut drag, true, false);
    assert_eq!(l.zoom, 200);
    for (y, x) in [(300, 214), (360, 376)] {
        l.pointer = Some((x, y));
        interact(&mut l, &mut drag, true, true);
    }
    assert_eq!((l.x, l.y), (500, 1000));
    for (x, on) in [(350, true), (290, false), (350, true)] {
        l.pointer = Some((x, 510));
        interact(&mut l, &mut drag, true, true);
        assert_eq!((l.focus, l.knots, l.tracking), (7, on, true));
    }
    l.pointer = None;
    l.focus = 0;
    assert_eq!(Layout::parse(&l.encode()), l);
}
#[test]
fn editor_preview() {
    let mut l = Layout {
        style: 0,
        edit: true,
        focus: 5,
        ..DEFAULT
    };
    l.pointer = Some((310, 402));
    interact(&mut l, &mut None, true, true);
    assert!(l.above);
    l.pointer = None;
    let (dw, dh, _, _) = l.rect(1600, 900);
    let mut small = vec![0; (dw * dh * 4) as usize];
    render(
        &mut small,
        (dw, dh),
        126,
        "4",
        6480.,
        0.72,
        0.89,
        "KM/H",
        &l.palette(),
        Gauges::All,
    );
    let mut out = vec![];
    let (w, h) = compose(&mut out, &small, l, 1600, 900);
    assert_eq!(out.len(), (w * h * 4) as usize);
    let mut pixels = vec![];
    for y in 0..730 {
        pixels.extend_from_slice(&out[(y * 1600) * 4..(y * 1600 + 820) * 4]);
    }
    for p in pixels.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    std::fs::write("target/editor.bgra", pixels).unwrap();

    // Every device has its own hints.
    let mut shown = vec![out];
    for device in [Device::Xbox, Device::PlayStation] {
        l.device = device;
        let mut out = vec![];
        compose(&mut out, &small, l, 1600, 900);
        assert!(!shown.contains(&out));
        shown.push(out);
    }
    let mut pixels = vec![];
    for y in 0..585 {
        pixels.extend_from_slice(&shown[2][(y * 1600) * 4..(y * 1600 + 820) * 4]);
    }
    for p in pixels.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    std::fs::write("target/editor_pad.bgra", pixels).unwrap();
}

#[test]
fn keyboard_cycle() {
    let mut l = DEFAULT;
    l.adjust(1, false);
    assert!(l.style == 1);
    l.select(false);
    l.adjust(1, false);
    assert!(l.mph);
    l.select(false);
    l.adjust(1, false);
    assert_eq!(l.zoom, 105);
    l.select(false);
    l.adjust(-1, false);
    assert_eq!((l.x, l.y), (981, 968));
    l.adjust(1, true);
    assert_eq!(l.x, 982);
    l.select(false);
    l.adjust(1, false);
    assert_eq!((l.x, l.y), (982, 973));
    l.select(false);
    assert_eq!(l.focus, 5);
    l.adjust(1, false);
    assert!(l.above);
    l.adjust(-1, false);
    assert_eq!((l.x, l.y, l.zoom), (982, 973, 105));
    l.select(false);
    assert_eq!(l.focus, 6);
    l.adjust(-1, false);
    assert!(!l.tracking);
    assert!(!Layout::parse(&l.encode()).tracking);
    l.select(false);
    assert_eq!(l.focus, 7);
    l.adjust(1, false);
    assert!(l.knots);
    l.select(false);
    assert_eq!(l.focus, 8);
    l.adjust(1, false);
    assert_eq!(l.slot, 1);
    let own = l.color();
    l.select(false);
    l.adjust(-1, false);
    assert_eq!(l.color(), ((own.0 - 5).rem_euclid(360), own.1, own.2));
    l.select(false);
    l.adjust(-1, true);
    assert_eq!(l.color().1, own.1 - 1);
    l.select(false);
    for _ in 0..40 {
        l.adjust(-1, false);
    }
    assert_eq!(l.color().2, DARKEST);
    l.select(false);
    assert_eq!(l.focus, 12);
    l.adjust(1, false);
    assert_eq!(l.color(), own);
    l.select(false);
    assert_eq!(l.focus, 0);
    l.select(true);
    assert_eq!(l.focus, 12);
}

#[test]
fn mouse_colors() {
    let mut l = Layout {
        style: 3,
        edit: true,
        ..DEFAULT
    };
    let mut drag = None;
    let mut click = |l: &mut Layout, x, y| {
        l.pointer = Some((x, y));
        interact(l, &mut drag, true, true);
        interact(l, &mut drag, false, false);
    };
    click(&mut l, 640, 110);
    assert_eq!((l.focus, l.slot), (8, 1));
    for (y, focus) in [(180, 9), (240, 10), (300, 11)] {
        click(&mut l, 768, y);
        assert_eq!(l.focus, focus);
    }
    assert_eq!(l.colors[3], [None, Some((359, 100, 100)), None]);
    click(&mut l, 444, 300);
    assert_eq!(l.color(), (359, 100, DARKEST));
    // Colours belong to one style.
    l.style = 0;
    assert_eq!(l.colors[0], [None; 3]);
    click(&mut l, 606, 348);
    l.style = 3;
    assert!(l.colors[3][1].is_some());
    click(&mut l, 606, 348);
    assert_eq!(l.colors, DEFAULT.colors);
    assert_eq!((l.x, l.y, l.zoom), (DEFAULT.x, DEFAULT.y, DEFAULT.zoom));
}
