use super::{Actor, Kind, MeadowView, PlayerId, Subject};
use realm::render::{Camera2d, Color, Frame, Layer, Vec2};

pub(super) const HEADER: f32 = 72.;
pub(super) const FOOTER: f32 = 90.;

fn ink(rgb: u32) -> Color {
    let channel = |shift: u32| {
        let value = ((rgb >> shift) & 255) as f32 / 255.;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    [channel(16), channel(8), channel(0), 1.]
}

pub(super) fn camera([width, height]: [u32; 2]) -> Camera2d {
    let size = Vec2::new(width as f32, height as f32);
    let zoom = (size.x / 30.).min((size.y - HEADER - FOOTER) / 18.).max(1.);
    let mut cam = Camera2d::default();
    cam.set_zoom(zoom);
    cam.pan(-Vec2::new(size.x * 0.5, (size.y + HEADER - FOOTER) * 0.5) / zoom);
    cam
}

fn path(layer: &mut Layer, points: &[[f32; 2]], width: f32, color: Color) {
    for pair in points.windows(2) {
        layer.line(pair[0], pair[1], width, color);
    }
    for &point in points {
        layer.circle(point, width * 0.5, color);
    }
}

pub(super) fn landscape(f: &mut Frame, camera: &Camera2d) {
    f.clear(ink(0x476e55));
    f.set_camera(camera);
    f.rect([-14.5, -8.5], [29., 17.], ink(0xa5ba73));
    // Soft hummocks define the wooded west bank and the lichen-covered eastern outcrop.
    for (x, y, r, c) in [
        (-9., -4.2, 3.7, 0x8bab68),
        (-6., -3., 2.8, 0x8bab68),
        (-9., 4., 2.6, 0x8bab68),
        (1.5, 5.5, 2.5, 0x8bab68),
        (8.5, -4., 3.1, 0xb6ba84),
        (5.4, -2.4, 1.8, 0xb6ba84),
    ] {
        f.circle([x, y], r, ink(c));
    }
    let track = [
        [-14., 2.2],
        [-10., 1.3],
        [-7., 0.15],
        [-3.5, 0.7],
        [0., 0.1],
        [3.2, 0.8],
        [6.4, 0.6],
        [10., -0.8],
        [14., -1.3],
    ];
    path(f, &track, 1.55, ink(0xc1b789));
    path(f, &track, 1.27, ink(0xd3c696));
    path(
        f,
        &[[1., 0.25], [1.8, -1.], [3.7, -2.], [5.3, -3.2], [7.8, -3.8]],
        0.56,
        ink(0xcfc394),
    );

    // Deterministic tufts, seed heads and groups of small meadow flowers.
    let mut rng = realm::runtime::DetRng::new(7009);
    for i in 0..380 {
        let x = rng.range(0..2780) as f32 / 100. - 13.9;
        let y = rng.range(0..1580) as f32 / 100. - 7.9;
        let p = Vec2::new(x, y);
        let on_track = track.windows(2).any(|s| {
            let a = Vec2::from(s[0]);
            let d = Vec2::from(s[1]) - a;
            (a + d * ((p - a).dot(d) / d.length_squared()).clamp(0., 1.)).distance(p) < 0.74
        });
        if on_track {
            f.line(p, p + Vec2::new(0.12, 0.), 0.045, ink(0xb6ac7e));
        } else {
            let blade = ink(if i % 3 == 0 { 0x76985b } else { 0x93ab66 });
            f.line(p, p + Vec2::new(-0.08, -0.13), 0.052, blade);
            f.line(p, p + Vec2::new(0.08, -0.18), 0.055, blade);
            if i % 8 == 0 {
                f.circle(p + Vec2::new(0.08, -0.2), 0.085, ink(0xffe8a5));
                f.circle(p + Vec2::new(-0.09, -0.14), 0.065, ink(0xfff6cd));
            }
        }
    }
}

pub(super) fn actor(f: &mut Frame, actor: Actor, me: PlayerId) {
    let at = actor.at;
    let point = |x, y| at + Vec2::new(x, y);
    let bark = ink(0x825737);
    let shade = ink(0x83965c);
    match actor.subject {
        Subject::Site(mark) if mark.kind == Kind::Willow => {
            f.line(point(-0.65, 0.26), point(0.72, 0.26), 0.38, shade);
            f.rect(point(-0.18, -0.56), [0.36, 0.83], bark);
            f.line(point(-0.3, 0.27), point(-0.04, 0.06), 0.13, bark);
            f.line(point(0.27, 0.29), point(0.05, 0.05), 0.12, bark);
            if mark.remaining == 0 {
                f.rect(point(-0.2, -0.23), [0.4, 0.25], ink(0xc09157));
                f.line(point(-0.18, -0.55), point(0.18, -0.55), 0.09, ink(0xf3d297));
                return;
            }
            for (x, y, r, c) in [
                (0., -0.83, 0.86, 0x315e4d),
                (-0.46, -0.70, 0.62, 0x356950),
                (0.49, -0.75, 0.65, 0x356950),
                (0.24, -1.13, 0.64, 0x488257),
                (-0.4, -1.12, 0.62, 0x528d59),
                (-0.14, -1.43, 0.46, 0x6ca15e),
            ] {
                f.circle(point(x, y), r, ink(c));
            }
            for (x, y) in [
                (-0.75, -0.96),
                (-0.46, -1.4),
                (-0.08, -1.58),
                (0.34, -1.23),
                (0.72, -0.94),
            ] {
                f.line(point(x, y), point(x - 0.05, y + 0.22), 0.07, ink(0x93b56c));
            }
        }
        Subject::Site(mark) if mark.kind == Kind::Seam => {
            f.line(point(-0.74, 0.3), point(0.8, 0.3), 0.29, shade);
            for (x, y, r) in [(-0.46, 0., 0.39), (0., -0.18, 0.63), (0.49, -0.02, 0.42)] {
                f.circle(point(x, y), r, ink(0x526666));
                f.circle(point(x - 0.05, y - 0.12), r * 0.88, ink(0x82958a));
                f.line(
                    point(x - r * 0.55, y - 0.17),
                    point(x + r * 0.18, y - r * 0.66),
                    0.09,
                    ink(0xa7b3a0),
                );
            }
            if mark.remaining > 0 {
                for (x, y) in [(-0.25, -0.32), (0.05, -0.41), (0.36, -0.14)] {
                    f.line(
                        point(x - 0.08, y + 0.12),
                        point(x + 0.08, y - 0.12),
                        0.17,
                        ink(0xf1b555),
                    );
                }
            }
        }
        Subject::Site(mark) => {
            f.circle(point(0.08, 0.17), 0.39, shade);
            if mark.remaining == 0 {
                f.circle(point(0., 0.07), 0.24, ink(0x9a5242));
                return;
            }
            f.rect(point(-0.23, -0.16), [0.46, 0.45], ink(0x394f46));
            f.circle(point(0., -0.35), 0.32, ink(0x7f9b61));
            for side in [-1., 1.] {
                f.line(
                    point(side * 0.22, -0.33),
                    point(side * 0.49, -0.53),
                    0.15,
                    ink(0x7f9b61),
                );
                f.circle(point(side * 0.12, -0.34), 0.049, ink(0x253f39));
                f.rect(point(side * 0.16 - 0.08, 0.19), [0.16, 0.14], ink(0x394f46));
            }
            f.circle(point(0., -0.62), 0.27, ink(0xb6664e));
            f.line(point(-0.33, -0.51), point(0.32, -0.51), 0.13, ink(0xe4935d));
            if mark.remaining < super::Landmark::fresh(Kind::Goblin).remaining {
                f.rect(point(-0.40, -1.03), [0.8, 0.10], ink(0x394f46));
                f.rect(
                    point(-0.40, -1.03),
                    [0.8 * mark.remaining as f32 / 6., 0.10],
                    ink(0xf2ab67),
                );
            }
        }
        Subject::Player(id) => {
            let mine = id == me;
            f.circle(point(0.04, 0.14), 0.43, shade);
            if mine {
                f.circle(point(0., 0.09), 0.38, ink(0xf7d780));
                f.circle(point(0., 0.09), 0.31, shade);
            }
            let coat = ink(if mine { 0x3b6679 } else { 0x945973 });
            f.rect(point(-0.23, -0.3), [0.46, 0.53], coat);
            f.line(point(-0.25, -0.23), point(0.23, 0.06), 0.09, ink(0xc79157));
            f.circle(point(0., -0.46), 0.25, ink(0xe6ba88));
            f.rect(point(-0.24, -0.78), [0.45, 0.22], ink(0xc68c48));
            f.line(point(-0.4, -0.57), point(0.4, -0.57), 0.12, ink(0xf0c16c));
            if !mine {
                f.text(
                    point(-0.34, -1.22),
                    0.028,
                    ink(0x263f3c),
                    &format!("P{}", id.0),
                );
            }
        }
    }
}

pub(super) fn hud(frame: &mut Frame, view: &MeadowView, me: PlayerId) {
    let [w, h] = frame.size().map(|v| v as f32);
    let hud = frame.hud();
    let dark = ink(0x193e3b);
    let cream = ink(0xfff0c8);
    let mint = ink(0xb4d1aa);
    let gold = ink(0xedbd6d);
    hud.rect([0., 0.], [w, HEADER], dark);
    hud.rect([0., HEADER - 3.], [w, 3.], gold);
    // Scale the chrome on smaller windows independently of the world camera.
    let s = (w / 850.).clamp(0.45, 1.);
    hud.text([18. * s, 14.], 3. * s, cream, "Clearing");
    hud.text(
        [19. * s, 47.],
        1.25 * s,
        mint,
        &format!("MEADOW  /  PLAYER {}", me.0),
    );
    if let Some(pack) = view.pack {
        let left = w - 356. * s;
        hud.text(
            [left, 15.],
            1.5 * s,
            gold,
            &format!("PACK    {} log   {} ore", pack.logs, pack.ore),
        );
        hud.text(
            [left, 42.],
            1.5 * s,
            cream,
            &format!(
                "Woodcutting {}    Mining {}",
                pack.wood_level, pack.mine_level
            ),
        );
    }
    let lines = if view.chat.is_some() {
        ((h - HEADER - FOOTER).max(0.) / 15.).min(8.) as usize + 2
    } else {
        2
    };
    let top = h - FOOTER - (lines - 2) as f32 * 15.;
    hud.rect([0., top], [w, h - top], dark);
    hud.rect([0., top], [w, 2.], mint);
    hud.text([14. * s, top + 10.], 1.25 * s, gold, &view.hint(me));
    let columns = ((w - 28. * s) / (10. * s)).max(1.) as usize;
    let mut y = h - 45.;
    for message in view.messages.iter().rev() {
        let letters: Vec<_> = message.chars().collect();
        for line in letters.chunks(columns).rev() {
            if y < top + 29. {
                break;
            }
            hud.text(
                [14. * s, y],
                1.25 * s,
                cream,
                &line.iter().collect::<String>(),
            );
            y -= 15.;
        }
        if y < top + 29. {
            break;
        }
    }
    let chat = match &view.chat {
        Some(line) => {
            let max = ((w - 100. * s) / (12. * s)).max(1.) as usize;
            let skip = line.chars().count().saturating_sub(max);
            format!("Say > {}_", line.chars().skip(skip).collect::<String>())
        }
        None => "[Enter] Chat".into(),
    };
    hud.text([14. * s, h - 21.], 1.5 * s, mint, &chat);
}
