#![allow(dead_code)]
//! Saját rajzolású grafikák (róka, ikonok, háttér) – minden vektorosan, képfájl nélkül.

use egui::{Align2, Color32, Pos2, Rect, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use crate::kit::{self, Fam, alpha, hex, lerp};

fn poly(ui: &Ui, pts: Vec<Pos2>, fill: Color32) {
    // Nem feltétlenül konvex alakzatok: legyezős háromszögelés a súlypontból.
    let c = pts.iter().fold(Vec2::ZERO, |a, p| a + p.to_vec2()) / pts.len() as f32;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(c.to_pos2(), fill);
    for p in &pts {
        mesh.colored_vertex(*p, fill);
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    ui.painter().add(Shape::mesh(mesh));
}

fn tri(ui: &Ui, a: Pos2, b: Pos2, c: Pos2, fill: Color32) {
    ui.painter().add(Shape::convex_polygon(vec![a, b, c], fill, Stroke::NONE));
}

// ---------------------------------------------------------------- háttér

/// Determinisztikus álvéletlen (csillagokhoz).
fn rng(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / (1u32 << 24) as f32
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Backdrop {
    /// Főoldal: lila köd, alul izzó láva.
    Lava,
    /// Aloldalak: kék-lila örvény.
    Nebula,
    /// Névjegy: sötét, halvány ködfoltok.
    Dark,
}

pub fn background(ui: &Ui, rect: Rect, kind: Backdrop, t: f64) {
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, hex(0x07040c));
    let w = rect.width();
    let h = rect.height();
    let at = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    match kind {
        Backdrop::Lava => {
            kit::glow(ui, at(0.5, 0.30), vec2(520.0, 300.0), alpha(hex(0x2c1450), 150));
            kit::glow(ui, at(0.25, 0.45), vec2(300.0, 220.0), alpha(hex(0x24123c), 120));
            kit::glow(ui, at(0.78, 0.40), vec2(280.0, 200.0), alpha(hex(0x2a1240), 120));
            // láva alul, lassan pulzál
            let pulse = (t * 0.6).sin() as f32 * 0.5 + 0.5;
            kit::glow(ui, at(0.5, 1.05), vec2(620.0, 220.0), alpha(hex(0x5a1008), (100.0 + 30.0 * pulse) as u8));
            kit::glow(ui, at(0.62, 0.93), vec2(220.0, 70.0), alpha(hex(0xa8300a), (50.0 + 30.0 * pulse) as u8));
            kit::glow(ui, at(0.30, 0.96), vec2(180.0, 55.0), alpha(hex(0x8a2208), 60));
            kit::glow(ui, at(0.85, 0.98), vec2(160.0, 50.0), alpha(hex(0x8a2208), 55));
            // izzó foltok a talajon
            let mut s = 7u32;
            for _ in 0..18 {
                let x = rng(&mut s) * w;
                let y = h * (0.84 + rng(&mut s) * 0.15);
                let rr = 30.0 + rng(&mut s) * 70.0;
                kit::glow(ui, pos2(rect.left() + x, rect.top() + y), vec2(rr, rr * 0.35), alpha(hex(0xe0501a), (30.0 + 50.0 * rng(&mut s)) as u8));
            }
        }
        Backdrop::Nebula => {
            kit::glow(ui, at(0.80, 0.30), vec2(420.0, 260.0), alpha(hex(0x1e1c5a), 150));
            kit::glow(ui, at(0.20, 0.75), vec2(420.0, 220.0), alpha(hex(0x2a1450), 140));
            kit::glow(ui, at(0.55, 0.55), vec2(300.0, 160.0), alpha(hex(0x3a1640), 90));
            kit::glow(ui, at(0.95, 0.70), vec2(240.0, 200.0), alpha(hex(0x18307a), 110));
            // örvénycsíkok
            for k in 0..5 {
                let mut pts = Vec::new();
                for i in 0..60 {
                    let u = i as f32 / 59.0;
                    let x = u * w;
                    let y = h * (0.35 + 0.08 * k as f32) + (u * 5.0 + k as f32 + t as f32 * 0.05).sin() * 50.0 - u * 120.0;
                    pts.push(pos2(rect.left() + x, rect.top() + y));
                }
                painter.add(Shape::line(pts, Stroke::new(18.0, alpha(hex(0x5a3aa8), 10))));
            }
        }
        Backdrop::Dark => {
            kit::glow(ui, at(0.15, 0.25), vec2(320.0, 220.0), alpha(hex(0x24123c), 120));
            kit::glow(ui, at(0.85, 0.70), vec2(320.0, 240.0), alpha(hex(0x1c1444), 120));
        }
    }
    let mut s = 1234u32;
    for _ in 0..140 {
        let x = rng(&mut s) * w;
        let y = rng(&mut s) * h;
        let a = (40.0 + rng(&mut s) * 140.0) as u8;
        let tw = ((t * 1.7 + x as f64).sin() * 0.3 + 0.7) as f32;
        painter.circle_filled(pos2(rect.left() + x, rect.top() + y), 0.6 + rng(&mut s) * 0.7, alpha(Color32::WHITE, (a as f32 * tw) as u8));
    }
}

/// Ablakkeret: bal oldalon lila→zöld, jobbra zöld→narancs színátmenet.
pub fn window_border(ui: &Ui, rect: Rect) {
    let mut mesh = egui::Mesh::default();
    let mut strip = |x0: f32, x1: f32, top: Color32, bottom: Color32| {
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(pos2(x0, rect.top()), top);
        mesh.colored_vertex(pos2(x1, rect.top()), top);
        mesh.colored_vertex(pos2(x0, rect.bottom()), bottom);
        mesh.colored_vertex(pos2(x1, rect.bottom()), bottom);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base + 1, base + 3, base + 2);
    };
    strip(rect.left(), rect.left() + 2.0, hex(0x4a0aa0), hex(0x1b8a38));
    strip(rect.right() - 2.0, rect.right(), hex(0x5fc010), hex(0xc04e04));
    ui.painter().add(Shape::mesh(mesh));
    let bottom = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
    kit::grad_fill(ui, bottom, 0.0, hex(0x1b8a38), hex(0xc04e04), kit::Dir::Right);
}

// ---------------------------------------------------------------- róka

/// Ülő róka, saját low-poly rajz. A `rect` a teljes alak befoglaló doboza.
pub fn fox(ui: &Ui, rect: Rect) {
    let s = rect.width().min(rect.height() / 1.05) / 100.0;
    let o = pos2(rect.center().x - 50.0 * s, rect.top());
    let q = |x: f32, y: f32| o + vec2(x * s, y * s);
    let orange = hex(0xd9582a);
    let orange_d = hex(0xa83c18);
    let orange_l = hex(0xee8442);
    let white = hex(0xf2ebe4);
    let shade = hex(0xc8bdb4);
    let dark = hex(0x2e1610);

    // talaj-árnyék
    ui.painter().add(Shape::ellipse_filled(q(56.0, 101.0), vec2(42.0 * s, 4.5 * s), alpha(Color32::BLACK, 130)));
    // farok: hátul felível, elöl a lábak elé kanyarodik
    poly(ui, vec![q(66.0, 70.0), q(84.0, 58.0), q(96.0, 64.0), q(98.0, 80.0), q(90.0, 95.0), q(70.0, 101.0), q(46.0, 101.0), q(52.0, 95.0), q(74.0, 90.0), q(82.0, 78.0)], orange_d);
    poly(ui, vec![q(84.0, 58.0), q(92.0, 54.0), q(99.0, 60.0), q(98.0, 72.0), q(96.0, 64.0)], orange);
    poly(ui, vec![q(46.0, 101.0), q(34.0, 100.0), q(40.0, 96.0), q(52.0, 95.0)], white);
    // test (körte alak)
    poly(ui, vec![q(36.0, 48.0), q(62.0, 48.0), q(72.0, 66.0), q(74.0, 86.0), q(66.0, 98.0), q(32.0, 98.0), q(26.0, 84.0), q(28.0, 64.0)], orange);
    // comb
    poly(ui, vec![q(56.0, 66.0), q(70.0, 64.0), q(76.0, 80.0), q(72.0, 94.0), q(60.0, 97.0), q(54.0, 84.0)], orange_d);
    tri(ui, q(36.0, 48.0), q(28.0, 64.0), q(34.0, 70.0), orange_l);
    // mellkas
    poly(ui, vec![q(39.0, 44.0), q(59.0, 44.0), q(57.0, 62.0), q(49.0, 74.0), q(41.0, 62.0)], white);
    tri(ui, q(49.0, 74.0), q(57.0, 62.0), q(53.0, 58.0), shade);
    // mellső lábak
    poly(ui, vec![q(38.0, 70.0), q(45.0, 70.0), q(45.0, 98.0), q(38.0, 98.0)], orange);
    poly(ui, vec![q(48.0, 70.0), q(55.0, 70.0), q(55.0, 98.0), q(48.0, 98.0)], orange_d);
    poly(ui, vec![q(37.0, 94.0), q(46.0, 94.0), q(46.0, 99.5), q(36.0, 99.5)], dark);
    poly(ui, vec![q(47.0, 94.0), q(56.0, 94.0), q(56.0, 99.5), q(47.0, 99.5)], dark);
    // fülek
    tri(ui, q(29.0, 22.0), q(26.0, 0.0), q(44.0, 15.0), orange);
    tri(ui, q(31.0, 18.0), q(28.5, 5.0), q(39.0, 15.0), dark);
    tri(ui, q(69.0, 22.0), q(72.0, 0.0), q(54.0, 15.0), orange_d);
    tri(ui, q(67.0, 18.0), q(69.5, 5.0), q(59.0, 15.0), dark);
    // fej
    poly(ui, vec![q(29.0, 20.0), q(49.0, 14.0), q(69.0, 20.0), q(75.0, 33.0), q(61.0, 45.0), q(49.0, 52.0), q(37.0, 45.0), q(23.0, 33.0)], orange);
    tri(ui, q(49.0, 14.0), q(69.0, 20.0), q(75.0, 33.0), orange_d);
    poly(ui, vec![q(43.0, 17.0), q(49.0, 15.0), q(55.0, 17.0), q(49.0, 31.0)], orange_l);
    // pofa
    poly(ui, vec![q(23.0, 33.0), q(33.0, 35.0), q(43.0, 40.0), q(49.0, 52.0), q(37.0, 45.0)], white);
    poly(ui, vec![q(75.0, 33.0), q(65.0, 35.0), q(55.0, 40.0), q(49.0, 52.0), q(61.0, 45.0)], shade);
    tri(ui, q(43.0, 40.0), q(55.0, 40.0), q(49.0, 52.0), white);
    // szemek, orr
    for x in [40.5, 57.5] {
        ui.painter().add(Shape::ellipse_filled(q(x, 31.0), vec2(2.8 * s, 2.0 * s), hex(0xf0b030)));
        ui.painter().circle_filled(q(x, 31.0), 1.3 * s, Color32::BLACK);
    }
    tri(ui, q(46.0, 48.0), q(52.0, 48.0), q(49.0, 52.0), Color32::BLACK);
}

// ---------------------------------------------------------------- ikonok

/// Négy ablakos logó (tetszőleges színnel).
pub fn win_logo(ui: &Ui, rect: Rect, color: Color32, color2: Color32) {
    let g = rect.width() * 0.06;
    let hw = (rect.width() - g) / 2.0;
    let hh = (rect.height() - g) / 2.0;
    for (i, (x, y)) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
        let r = Rect::from_min_size(rect.min + vec2(x * (hw + g), y * (hh + g)), vec2(hw, hh));
        let c = if i == 0 { lerp(color, color2, 0.0) } else { lerp(color, color2, i as f32 / 3.0) };
        kit::grad_fill(ui, r, 0.0, lerp(c, Color32::WHITE, 0.25), c, kit::Dir::Diag);
    }
}

/// Vissza-gomb: szürke „^” két ferde szárral, világos élekkel.
pub fn chevron(ui: &Ui, rect: Rect, hovered: bool) {
    let c = rect.center().x;
    let (top, bot) = (rect.top(), rect.bottom());
    let w = rect.width() / 2.0;
    let inner = top + rect.height() * 0.45;
    let fill = if hovered { hex(0x8a8a90) } else { hex(0x5e5e62) };
    let edge = if hovered { hex(0xd0d0d8) } else { hex(0x9a9aa0) };
    tri(ui, pos2(c, top), pos2(c, inner), pos2(c - w, bot - 4.0), fill);
    tri(ui, pos2(c, inner), pos2(c - w + 7.0, bot), pos2(c - w, bot - 4.0), fill);
    tri(ui, pos2(c, top), pos2(c + w, bot - 4.0), pos2(c, inner), fill);
    tri(ui, pos2(c, inner), pos2(c + w, bot - 4.0), pos2(c + w - 7.0, bot), fill);
    ui.painter().line_segment([pos2(c, top), pos2(c - w, bot - 4.0)], Stroke::new(1.0, lerp(fill, Color32::WHITE, 0.25)));
    ui.painter().line_segment([pos2(c, inner), pos2(c + w - 7.0, bot)], Stroke::new(1.3, edge));
    ui.painter().line_segment([pos2(c + w, bot - 4.0), pos2(c + w - 7.0, bot)], Stroke::new(1.3, edge));
}

/// Kis „i” infó ikon (kék kör).
pub fn info_icon(ui: &Ui, c: Pos2, r: f32) {
    kit::glow(ui, c, vec2(r * 1.4, r * 1.4), alpha(hex(0x3a8af0), 120));
    ui.painter().circle(c, r, hex(0x1a6ad8), Stroke::new(2.0, hex(0xc8e0ff)));
    ui.painter().text(c, Align2::CENTER_CENTER, "i", kit::font(r * 1.3, Fam::Bold), Color32::WHITE);
}

/// Fogaskerék ikon körkörös nyilakkal (energiaséma).
pub fn gear(ui: &Ui, c: Pos2, r: f32) {
    let teeth = 10;
    let mut pts = Vec::new();
    for i in 0..teeth * 4 {
        let a = i as f32 / (teeth * 4) as f32 * std::f32::consts::TAU;
        let rr = if (i / 2) % 2 == 0 { r } else { r * 0.80 };
        pts.push(c + vec2(a.cos(), a.sin()) * rr);
    }
    poly(ui, pts, hex(0x7a2ad0));
    ui.painter().circle_filled(c, r * 0.62, hex(0x3a148a));
    ui.painter().circle_stroke(c, r * 0.42, Stroke::new(r * 0.10, hex(0x3ac0f0)));
    tri(ui, c + vec2(r * 0.42, -r * 0.18), c + vec2(r * 0.60, r * 0.05), c + vec2(r * 0.25, r * 0.05), hex(0x3ac0f0));
}

/// Laptop ikon piros lefelé nyíllal (fedél lecsukása).
pub fn laptop(ui: &Ui, rect: Rect) {
    let scr = Rect::from_min_max(rect.min + vec2(rect.width() * 0.12, 0.0), pos2(rect.right() - rect.width() * 0.12, rect.top() + rect.height() * 0.68));
    ui.painter().rect(scr, 3.0, hex(0x1a1a1e), Stroke::new(2.0, hex(0x3a3a40)), StrokeKind::Inside);
    kit::grad_fill(ui, scr.shrink(4.0), 0.0, hex(0x4a6ad8), hex(0x1a2a7a), kit::Dir::Down);
    let c = scr.center();
    for dy in [-8.0, 2.0] {
        ui.painter().add(Shape::line(vec![c + vec2(-9.0, dy - 4.0), c + vec2(0.0, dy + 4.0), c + vec2(9.0, dy - 4.0)], Stroke::new(3.0, hex(0xe02a2a))));
    }
    poly(ui, vec![pos2(rect.left(), rect.bottom()), pos2(scr.left(), scr.bottom() + 2.0), pos2(scr.right(), scr.bottom() + 2.0), pos2(rect.right(), rect.bottom())], hex(0x2a2a30));
    for i in 0..4 {
        let y = scr.bottom() + 6.0 + i as f32 * 5.0;
        ui.painter().line_segment([pos2(scr.left() - i as f32 * 2.0, y), pos2(scr.right() + i as f32 * 2.0, y)], Stroke::new(1.0, hex(0x4a4a50)));
    }
}

/// Monitor körkörös zöld nyíllal (Windows Update).
pub fn update_icon(ui: &Ui, rect: Rect) {
    let scr = Rect::from_min_size(rect.min, vec2(rect.width() * 0.78, rect.height() * 0.62));
    ui.painter().rect(scr, 2.0, hex(0x2a3a8a), Stroke::new(2.0, hex(0xc8d0e8)), StrokeKind::Inside);
    kit::grad_fill(ui, scr.shrink(3.0), 0.0, hex(0x5a9af0), hex(0x2a5ac8), kit::Dir::Diag);
    ui.painter().rect_filled(Rect::from_center_size(pos2(scr.center().x, scr.bottom() + 4.0), vec2(14.0, 4.0)), 0.0, hex(0xa8b0c8));
    let c = pos2(rect.right() - rect.width() * 0.22, rect.bottom() - rect.height() * 0.30);
    let mut pts = Vec::new();
    for i in 0..=14 {
        let a = (200.0 - 220.0 * i as f32 / 14.0).to_radians();
        pts.push(c + vec2(a.cos(), -a.sin()) * 11.0);
    }
    ui.painter().add(Shape::line(pts.clone(), Stroke::new(4.0, hex(0x18c8a0))));
    let end = *pts.last().unwrap();
    tri(ui, end + vec2(-6.0, -2.0), end + vec2(6.0, -4.0), end + vec2(2.0, 7.0), hex(0x18c8a0));
}

/// Piros pajzs fehér X-szel.
pub fn shield_x(ui: &Ui, rect: Rect) {
    let c = rect.center();
    let w = rect.width() / 2.0;
    let h = rect.height();
    let pts = vec![
        pos2(c.x, rect.top()),
        pos2(c.x + w, rect.top() + h * 0.15),
        pos2(c.x + w * 0.95, rect.top() + h * 0.55),
        pos2(c.x + w * 0.55, rect.top() + h * 0.85),
        pos2(c.x, rect.bottom()),
        pos2(c.x - w * 0.55, rect.top() + h * 0.85),
        pos2(c.x - w * 0.95, rect.top() + h * 0.55),
        pos2(c.x - w, rect.top() + h * 0.15),
    ];
    poly(ui, pts.clone(), hex(0xd8d8dc));
    let inner: Vec<Pos2> = pts.iter().map(|p| c + (*p - c) * 0.86).collect();
    poly(ui, inner, hex(0xc81a1a));
    let left_half = vec![pos2(c.x, rect.top() + h * 0.07), pos2(c.x, rect.bottom() - h * 0.07), pos2(c.x - w * 0.47, rect.top() + h * 0.80), pos2(c.x - w * 0.82, rect.top() + h * 0.52), pos2(c.x - w * 0.86, rect.top() + h * 0.19)];
    poly(ui, left_half, hex(0xe83a3a));
    let s = Stroke::new(w * 0.22, Color32::WHITE);
    let d = w * 0.38;
    ui.painter().line_segment([c + vec2(-d, -d), c + vec2(d, d)], s);
    ui.painter().line_segment([c + vec2(d, -d), c + vec2(-d, d)], s);
}

/// Sárga figyelmeztető háromszög felkiáltójellel.
pub fn warning(ui: &Ui, rect: Rect) {
    let a = pos2(rect.center().x, rect.top());
    let b = pos2(rect.right(), rect.bottom());
    let c = pos2(rect.left(), rect.bottom());
    tri(ui, a, b, c, hex(0xf8c800));
    tri(ui, a + vec2(0.0, 6.0), b + vec2(-5.0, -2.0), c + vec2(5.0, -2.0), hex(0xffe030));
    let x = rect.center().x;
    let s = Stroke::new(rect.width() * 0.09, Color32::BLACK);
    ui.painter().line_segment([pos2(x, rect.top() + rect.height() * 0.30), pos2(x, rect.top() + rect.height() * 0.68)], s);
    ui.painter().circle_filled(pos2(x, rect.top() + rect.height() * 0.82), rect.width() * 0.055, Color32::BLACK);
}

/// Nagy zöld pipa.
pub fn checkmark(ui: &Ui, rect: Rect) {
    let q = |x: f32, y: f32| rect.min + vec2(x * rect.width(), y * rect.height());
    poly(ui, vec![q(0.02, 0.55), q(0.20, 0.42), q(0.38, 0.66), q(0.85, 0.02), q(1.0, 0.12), q(0.40, 1.0)], hex(0x0a8a1a));
    poly(ui, vec![q(0.0, 0.50), q(0.18, 0.38), q(0.36, 0.60), q(0.83, 0.0), q(0.97, 0.08), q(0.38, 0.94)], hex(0x22e83a));
}

/// Hálózati illusztráció: földgömb fehér fényben, körben gépekkel.
pub fn network_globe(ui: &Ui, rect: Rect) {
    let c = rect.center();
    kit::glow(ui, c, vec2(rect.width() * 0.55, rect.height() * 0.55), alpha(Color32::WHITE, 220));
    kit::glow(ui, c, vec2(rect.width() * 0.40, rect.height() * 0.40), alpha(Color32::WHITE, 255));
    ui.painter().circle(c, 22.0, hex(0x2a3a8a), Stroke::new(1.5, hex(0x1a2a6a)));
    for dx in [-8.0, 6.0] {
        ui.painter().add(Shape::ellipse_filled(c + vec2(dx, -4.0), vec2(7.0, 9.0), hex(0x4a6ad8)));
    }
    let n = 9;
    for i in 0..n {
        let a = std::f32::consts::PI * (1.05 + i as f32 / (n - 1) as f32 * 0.9);
        let pc = c + vec2(a.cos() * rect.width() * 0.40, a.sin() * rect.height() * 0.38 + 18.0);
        let pc = if i % 2 == 0 { pc } else { pc + vec2(0.0, 26.0) };
        ui.painter().line_segment([c, pc], Stroke::new(1.0, hex(0x3a3a6a)));
        let scr = Rect::from_center_size(pc, vec2(20.0, 14.0));
        ui.painter().rect(scr, 1.0, hex(0x2a3a9a), Stroke::new(1.5, hex(0x5a5a7a)), StrokeKind::Inside);
    }
    for i in 0..5 {
        let a = std::f32::consts::PI * (0.15 + i as f32 * 0.17);
        let pc = c + vec2(a.cos() * rect.width() * 0.38, a.sin() * rect.height() * 0.30);
        ui.painter().line_segment([c, pc], Stroke::new(1.0, hex(0x3a3a6a)));
        let scr = Rect::from_center_size(pc, vec2(22.0, 15.0));
        ui.painter().rect(scr, 1.0, hex(0x2a3a9a), Stroke::new(1.5, hex(0x5a5a7a)), StrokeKind::Inside);
    }
}

/// Le/fel nyíl (forgalomjelzőkhöz).
pub fn arrow(ui: &Ui, rect: Rect, up: bool, color: Color32) {
    let c = rect.center();
    let w = rect.width() / 2.0;
    let h = rect.height() / 2.0;
    let dark = lerp(color, Color32::BLACK, 0.35);
    if up {
        tri(ui, pos2(c.x, rect.top()), pos2(c.x + w, c.y), pos2(c.x - w, c.y), color);
        poly(ui, vec![pos2(c.x - w * 0.45, c.y), pos2(c.x + w * 0.45, c.y), pos2(c.x + w * 0.45, c.y + h), pos2(c.x - w * 0.45, c.y + h)], dark);
    } else {
        tri(ui, pos2(c.x, rect.bottom()), pos2(c.x - w, c.y), pos2(c.x + w, c.y), color);
        poly(ui, vec![pos2(c.x - w * 0.45, rect.top()), pos2(c.x + w * 0.45, rect.top()), pos2(c.x + w * 0.45, c.y), pos2(c.x - w * 0.45, c.y)], dark);
    }
}

/// Piros kör fehér hurkokkal (WireGuard jellegű).
pub fn wg_logo(ui: &Ui, c: Pos2, r: f32) {
    ui.painter().circle_filled(c, r, hex(0x8a1a1a));
    ui.painter().circle_filled(c, r * 0.92, hex(0xa82020));
    let s = Stroke::new(r * 0.12, Color32::WHITE);
    ui.painter().circle_stroke(c + vec2(0.0, -r * 0.30), r * 0.26, s);
    ui.painter().circle_stroke(c + vec2(0.0, r * 0.30), r * 0.26, s);
    ui.painter().line_segment([c + vec2(-r * 0.4, -r * 0.6), c + vec2(r * 0.3, -r * 0.7)], s);
}

/// Narancs gyűrű kulcslyukkal (OpenVPN jellegű).
pub fn ovpn_logo(ui: &Ui, c: Pos2, r: f32) {
    let mut pts = Vec::new();
    for i in 0..=30 {
        let a = (130.0 + 280.0 * i as f32 / 30.0).to_radians();
        pts.push(c + vec2(a.cos(), a.sin()) * r * 0.78);
    }
    ui.painter().add(Shape::line(pts, Stroke::new(r * 0.32, hex(0xf08a10))));
    ui.painter().circle_filled(c, r * 0.48, hex(0x1a2a5a));
    ui.painter().circle_filled(c + vec2(0.0, -r * 0.10), r * 0.16, Color32::BLACK);
    tri(ui, c + vec2(0.0, -r * 0.05), c + vec2(r * 0.17, r * 0.42), c + vec2(-r * 0.17, r * 0.42), Color32::BLACK);
}

/// Hajlékonylemez egérmutatóval (mutatók mentése).
pub fn floppy(ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 4.0, hex(0x1a4ab8));
    ui.painter().rect_filled(Rect::from_min_max(rect.min + vec2(rect.width() * 0.22, 0.0), pos2(rect.right() - rect.width() * 0.22, rect.top() + rect.height() * 0.36)), 0.0, hex(0xd8e0f0));
    ui.painter().rect_filled(Rect::from_min_max(pos2(rect.left() + 6.0, rect.center().y + 2.0), rect.max - vec2(6.0, 4.0)), 2.0, hex(0xf2f2f6));
    let t = rect.center() + vec2(2.0, 2.0);
    poly(ui, vec![t, t + vec2(0.0, 22.0), t + vec2(5.0, 17.0), t + vec2(9.0, 25.0), t + vec2(12.0, 23.0), t + vec2(8.0, 16.0), t + vec2(15.0, 16.0)], Color32::BLACK);
}

/// Kék körkörös frissítés nyilak.
pub fn refresh(ui: &Ui, c: Pos2, r: f32) {
    for k in 0..2 {
        let base = if k == 0 { 200.0 } else { 20.0 };
        let mut pts = Vec::new();
        for i in 0..=12 {
            let a = (base + 130.0 * i as f32 / 12.0).to_radians();
            pts.push(c + vec2(a.cos(), a.sin()) * r);
        }
        ui.painter().add(Shape::line(pts.clone(), Stroke::new(r * 0.32, hex(0x2a8ae8))));
        let end = *pts.last().unwrap();
        let dir = (end - pts[pts.len() - 2]).normalized();
        let nrm = vec2(-dir.y, dir.x);
        tri(ui, end + dir * r * 0.4, end + nrm * r * 0.4, end - nrm * r * 0.4, hex(0x2a8ae8));
    }
}

/// Lakat (zárt).
pub fn padlock(ui: &Ui, rect: Rect, color: Color32) {
    let body = Rect::from_min_max(pos2(rect.left(), rect.center().y - 2.0), rect.max);
    ui.painter().circle_stroke(pos2(rect.center().x, body.top()), rect.width() * 0.30, Stroke::new(3.0, color));
    ui.painter().rect_filled(body, 2.0, color);
    ui.painter().circle_filled(body.center(), 2.0, Color32::BLACK);
}

/// Kassza (hitelesítő adattároló ikon).
pub fn safe(ui: &Ui, rect: Rect) {
    kit::grad_fill(ui, rect, 3.0, hex(0xe8d070), hex(0x9a7a20), kit::Dir::Diag);
    ui.painter().rect_stroke(rect.shrink(4.0), 2.0, Stroke::new(1.5, hex(0x6a5010)), StrokeKind::Inside);
    ui.painter().circle(rect.center(), rect.width() * 0.18, hex(0xc8a840), Stroke::new(2.0, hex(0x5a4010)));
}

/// Földgömb pipával (internetbeállítások ikon).
pub fn globe_check(ui: &Ui, rect: Rect) {
    let c = rect.center() - vec2(4.0, 4.0);
    let r = rect.width() * 0.36;
    ui.painter().circle(c, r, hex(0x2a7ad8), Stroke::new(1.0, hex(0x1a4a8a)));
    ui.painter().add(Shape::ellipse_filled(c + vec2(-3.0, -2.0), vec2(r * 0.4, r * 0.6), hex(0x3aaa3a)));
    let doc = Rect::from_min_size(c + vec2(2.0, 2.0), vec2(r * 1.1, r * 1.2));
    ui.painter().rect(doc, 1.0, Color32::WHITE, Stroke::new(1.0, hex(0x8a8a8a)), StrokeKind::Inside);
    for i in 0..3 {
        let y = doc.top() + 5.0 + i as f32 * 5.0;
        ui.painter().line_segment([pos2(doc.left() + 4.0, y), pos2(doc.left() + 7.0, y + 2.0)], Stroke::new(1.5, hex(0x22a822)));
        ui.painter().line_segment([pos2(doc.left() + 9.0, y + 1.0), pos2(doc.right() - 3.0, y + 1.0)], Stroke::new(1.0, hex(0x4a4a4a)));
    }
}

/// Hangfal-páros erősítővel (hangvezérlő elfogás kártya).
pub fn speakers(ui: &Ui, rect: Rect) {
    let q = |x: f32, y: f32| rect.min + vec2(x, y);
    // vezetékek
    let wire = Stroke::new(2.0, hex(0xd8d8d8));
    ui.painter().add(Shape::line(vec![q(40.0, 25.0), q(30.0, 25.0), q(30.0, 92.0), q(45.0, 92.0)], wire));
    ui.painter().add(Shape::line(vec![q(150.0, 25.0), q(160.0, 25.0), q(160.0, 92.0), q(140.0, 92.0)], wire));
    for x in [62.0, 128.0] {
        let c = q(x, 25.0);
        ui.painter().rect_filled(Rect::from_center_size(c, vec2(54.0, 52.0)), 6.0, hex(0x1a1a1e));
        ui.painter().circle(c, 22.0, hex(0x2a2a30), Stroke::new(2.0, hex(0x8a8a90)));
        ui.painter().circle(c, 15.0, hex(0x18181c), Stroke::new(1.5, hex(0x5a5a60)));
        ui.painter().circle_filled(c, 6.0, hex(0x3a3a40));
    }
    let amp = Rect::from_min_max(q(48.0, 72.0), q(142.0, 106.0));
    kit::grad_fill(ui, amp, 2.0, hex(0x6a6a70), hex(0x2a2a30), kit::Dir::Down);
    ui.painter().rect_stroke(amp, 2.0, Stroke::new(1.0, hex(0x9a9aa0)), StrokeKind::Inside);
    for i in 0..8 {
        ui.painter().circle_filled(amp.left_top() + vec2(10.0 + i as f32 * 10.5, 20.0), 2.5, hex(0x1a1a1a));
    }
    ui.painter().rect_filled(Rect::from_min_size(amp.min + vec2(6.0, 4.0), vec2(30.0, 7.0)), 1.0, hex(0x0a2a0a));
}

/// Ablakelrendezés rács (húzásos méretezés illusztráció).
pub fn snap_grid(ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 3.0, hex(0x3a3a40));
    let cells = [
        (0.03, 0.06, 0.30, 0.47),
        (0.33, 0.06, 0.64, 0.47),
        (0.67, 0.06, 0.97, 0.47),
        (0.03, 0.53, 0.23, 0.94),
        (0.26, 0.53, 0.48, 0.94),
        (0.51, 0.53, 0.73, 0.94),
        (0.76, 0.53, 0.97, 0.94),
    ];
    for (x0, y0, x1, y1) in cells {
        let r = Rect::from_min_max(rect.min + vec2(x0 * rect.width(), y0 * rect.height()), rect.min + vec2(x1 * rect.width(), y1 * rect.height()));
        ui.painter().rect_filled(r, 1.0, hex(0x6a6a72));
    }
}

/// Perspektivikus Windows csempe (meghajtóikon minta).
pub fn win_tile(ui: &Ui, rect: Rect) {
    let q = |x: f32, y: f32| rect.min + vec2(x * rect.width(), y * rect.height());
    poly(ui, vec![q(0.0, 0.0), q(1.0, 0.1), q(1.0, 0.92), q(0.0, 1.0)], hex(0x1a1a2a));
    let blue = hex(0x1a7ae8);
    poly(ui, vec![q(0.20, 0.30), q(0.48, 0.25), q(0.48, 0.52), q(0.20, 0.55)], blue);
    poly(ui, vec![q(0.52, 0.24), q(0.90, 0.18), q(0.90, 0.51), q(0.52, 0.52)], blue);
    poly(ui, vec![q(0.20, 0.58), q(0.48, 0.56), q(0.48, 0.82), q(0.20, 0.84)], blue);
    poly(ui, vec![q(0.52, 0.56), q(0.90, 0.55), q(0.90, 0.86), q(0.52, 0.82)], blue);
    let stand = vec![q(0.15, 0.95), q(0.85, 0.85), q(0.95, 0.98), q(0.20, 1.05)];
    poly(ui, stand, hex(0x2a2a3a));
}

/// Kis kör alakú márka-jellegű ikon a böngésző/driver gombokhoz (egyszerű, saját forma).
pub fn badge(ui: &Ui, c: Pos2, r: f32, colors: &[Color32], glyph: &str) {
    let n = colors.len().max(1);
    for (i, col) in colors.iter().enumerate() {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let mut pts = vec![c];
        for k in 0..=10 {
            let a = a0 + (a1 - a0) * k as f32 / 10.0;
            pts.push(c + vec2(a.cos(), a.sin()) * r);
        }
        ui.painter().add(Shape::convex_polygon(pts, *col, Stroke::NONE));
    }
    if !glyph.is_empty() {
        ui.painter().circle_filled(c, r * 0.52, hex(0xf6f6f6));
        ui.painter().text(c, Align2::CENTER_CENTER, glyph, kit::font(r * 0.9, Fam::Bold), hex(0x202020));
    }
}

/// Római szám oszlop (telepítő központ csoportjelölője), `count` darab pillér.
pub fn roman(ui: &Ui, rect: Rect, count: usize) {
    let pw = 22.0;
    let gap = 6.0;
    let total = pw * count as f32 + gap * (count as f32 - 1.0);
    let x0 = rect.center().x - total / 2.0;
    for i in 0..count {
        let x = x0 + i as f32 * (pw + gap);
        let cap_t = Rect::from_min_max(pos2(x - 4.0, rect.top()), pos2(x + pw + 4.0, rect.top() + 8.0));
        let cap_b = Rect::from_min_max(pos2(x - 4.0, rect.bottom() - 8.0), pos2(x + pw + 4.0, rect.bottom()));
        let body = Rect::from_min_max(pos2(x + 3.0, rect.top() + 8.0), pos2(x + pw - 3.0, rect.bottom() - 8.0));
        for part in [cap_t, body, cap_b] {
            ui.painter().rect_filled(part, 1.0, hex(0x120a1e));
            kit::grad_border(ui, part, 1.0, 2.0, hex(0x7a2ae0), hex(0x5ac81a), kit::Dir::Down);
        }
        kit::grad_fill(ui, body.shrink(3.0), 0.0, hex(0x3a1a6a), hex(0xa85a10), kit::Dir::Down);
    }
}

/// Egérmutató-előnézet a szürke dobozban (szerepkör szerint).
pub fn cursor_preview(ui: &Ui, rect: Rect, role: usize) {
    ui.painter().rect_filled(rect, 0.0, hex(0x7a7a7e));
    let c = rect.center();
    match role {
        0 => poly(ui, vec![c + vec2(-6.0, -12.0), c + vec2(-6.0, 10.0), c + vec2(-1.0, 5.0), c + vec2(3.0, 13.0), c + vec2(6.0, 11.0), c + vec2(2.0, 4.0), c + vec2(9.0, 4.0)], Color32::WHITE),
        1 => {
            poly(ui, vec![c + vec2(-12.0, -12.0), c + vec2(-12.0, 6.0), c + vec2(-8.0, 2.0), c + vec2(-5.0, 9.0), c + vec2(-3.0, 8.0), c + vec2(-6.0, 1.0), c + vec2(-1.0, 1.0)], Color32::WHITE);
            ui.painter().circle_stroke(c + vec2(7.0, 6.0), 6.0, Stroke::new(2.5, hex(0x2a8ae8)));
        }
        2 => {
            ui.painter().circle_stroke(c, 10.0, Stroke::new(4.0, hex(0x2a8ae8)));
            ui.painter().circle_stroke(c, 10.0, Stroke::new(1.0, Color32::WHITE));
        }
        _ => {
            poly(ui, vec![c + vec2(-3.0, -12.0), c + vec2(1.0, -12.0), c + vec2(1.0, -2.0), c + vec2(9.0, 0.0), c + vec2(8.0, 12.0), c + vec2(-4.0, 12.0), c + vec2(-9.0, 2.0), c + vec2(-3.0, 3.0)], Color32::WHITE);
        }
    }
}

/// Kígyózó §-jel oszlop (névjegy).
pub fn section_mark(ui: &Ui, rect: Rect) {
    let c = rect.center();
    ui.painter().text(c, Align2::CENTER_CENTER, "§", kit::font(rect.height() * 0.9, Fam::Serif), hex(0xe8d020));
}
