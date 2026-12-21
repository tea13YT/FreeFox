#![allow(dead_code)]
//! Rajzoló- és vezérlőkészlet: neon panelek, gradiens gombok, ON/OFF kapcsolók,
//! legördülők és szövegmezők abszolút pozícióval.
//!
//! A koordináták a mintaképernyőképek pixelkoordinátái: a képeken az ablak
//! 2 px-lel lejjebb kezdődik, ezt az [`r`] és [`p`] segédfüggvények levonják.

use egui::{
    Align2, Color32, FontFamily, FontId, Mesh, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2, pos2, vec2,
};

const Y_OFF: f32 = 2.0;

/// Téglalap képernyőkép-koordinátákból.
pub fn r(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_min_max(pos2(x0, y0 - Y_OFF), pos2(x1, y1 - Y_OFF))
}

/// Pont képernyőkép-koordinátákból.
pub fn p(x: f32, y: f32) -> Pos2 {
    pos2(x, y - Y_OFF)
}

pub const fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

// ---------------------------------------------------------------- színek

pub const WHITE: Color32 = hex(0xf2f2f6);
pub const DIM: Color32 = hex(0x6c6c78);
pub const GREEN: Color32 = hex(0x1fc41f);

// ---------------------------------------------------------------- betűk

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fam {
    Regular,
    Bold,
    Serif,
    Display,
    Italic,
}

pub fn font(size: f32, fam: Fam) -> FontId {
    let family = match fam {
        Fam::Regular => FontFamily::Proportional,
        Fam::Bold => FontFamily::Name("bold".into()),
        Fam::Serif => FontFamily::Name("serif".into()),
        Fam::Display => FontFamily::Name("display".into()),
        Fam::Italic => FontFamily::Name("italic".into()),
    };
    FontId::new(size, family)
}

/// Egy- vagy többsoros szöveg (sorok `\n`-nel), az igazítás a teljes blokkra vonatkozik.
pub fn text(ui: &Ui, pos: Pos2, align: Align2, s: &str, size: f32, fam: Fam, color: Color32) -> Rect {
    let painter = ui.painter();
    let lines: Vec<&str> = s.split('\n').collect();
    if lines.len() == 1 {
        return painter.text(pos, align, s, font(size, fam), color);
    }
    let lh = size * 1.18;
    let total = lh * lines.len() as f32;
    let top = match align.y() {
        egui::Align::Min => pos.y,
        egui::Align::Center => pos.y - total / 2.0,
        egui::Align::Max => pos.y - total,
    };
    let mut out = Rect::NOTHING;
    for (i, line) in lines.iter().enumerate() {
        let lp = pos2(pos.x, top + lh * i as f32 + lh / 2.0);
        let a = Align2([align.x(), egui::Align::Center]);
        out = out.union(painter.text(lp, a, *line, font(size, fam), color));
    }
    out
}

/// Körvonalas (díszfeliratos) szöveg: előbb a körvonal 8 irányban, rá a kitöltés.
pub fn outlined(ui: &Ui, pos: Pos2, align: Align2, s: &str, size: f32, fam: Fam, fill: Color32, outline: Color32, w: f32) {
    let painter = ui.painter();
    let steps = 12;
    for i in 0..steps {
        let a = i as f32 / steps as f32 * std::f32::consts::TAU;
        painter.text(pos + vec2(a.cos(), a.sin()) * w, align, s, font(size, fam), outline);
    }
    painter.text(pos, align, s, font(size, fam), fill);
}

// ---------------------------------------------------------------- formák

/// Lekerekített téglalap kerületi pontjai, a bal felső saroktól az óramutató szerint.
fn rrect_points(rect: Rect, rad: f32, segs: usize) -> Vec<Pos2> {
    let rad = rad.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let corners = [
        (pos2(rect.right() - rad, rect.top() + rad), -90.0f32),
        (pos2(rect.right() - rad, rect.bottom() - rad), 0.0),
        (pos2(rect.left() + rad, rect.bottom() - rad), 90.0),
        (pos2(rect.left() + rad, rect.top() + rad), 180.0),
    ];
    let mut pts = Vec::with_capacity(4 * (segs + 1));
    for (c, start) in corners {
        for i in 0..=segs {
            let a = (start + 90.0 * i as f32 / segs as f32).to_radians();
            pts.push(c + vec2(a.cos(), a.sin()) * rad);
        }
    }
    pts
}

/// Színátmenet iránya: a téglalap egyik sarkától/élétől a másikig.
#[derive(Clone, Copy)]
pub enum Dir {
    Down,
    Right,
    /// bal felső → jobb alsó
    Diag,
    /// jobb felső → bal alsó
    AntiDiag,
}

fn grad_t(rect: Rect, pt: Pos2, dir: Dir) -> f32 {
    let u = (pt.x - rect.left()) / rect.width().max(1.0);
    let v = (pt.y - rect.top()) / rect.height().max(1.0);
    match dir {
        Dir::Down => v,
        Dir::Right => u,
        Dir::Diag => (u + v) / 2.0,
        Dir::AntiDiag => ((1.0 - u) + v) / 2.0,
    }
}

/// Lekerekített téglalap színátmenetes kitöltéssel.
pub fn grad_fill(ui: &Ui, rect: Rect, rad: f32, a: Color32, b: Color32, dir: Dir) {
    let pts = rrect_points(rect, rad, 6);
    let mut mesh = Mesh::default();
    let c = rect.center();
    mesh.colored_vertex(c, lerp(a, b, grad_t(rect, c, dir)));
    for &pt in &pts {
        mesh.colored_vertex(pt, lerp(a, b, grad_t(rect, pt, dir)));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// Színátmenetes körvonal (sáv) lekerekített téglalap körül.
pub fn grad_border(ui: &Ui, rect: Rect, rad: f32, w: f32, a: Color32, b: Color32, dir: Dir) {
    let outer = rrect_points(rect.expand(w / 2.0), rad + w / 2.0, 6);
    let inner = rrect_points(rect.shrink(w / 2.0), (rad - w / 2.0).max(0.0), 6);
    let mut mesh = Mesh::default();
    for (o, i) in outer.iter().zip(inner.iter()) {
        let col = lerp(a, b, grad_t(rect, *o, dir));
        mesh.colored_vertex(*o, col);
        mesh.colored_vertex(*i, col);
    }
    let n = outer.len() as u32;
    for k in 0..n {
        let (o0, i0) = (2 * k, 2 * k + 1);
        let (o1, i1) = (2 * ((k + 1) % n), 2 * ((k + 1) % n) + 1);
        mesh.add_triangle(o0, i0, o1);
        mesh.add_triangle(i0, i1, o1);
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// Lágy kör alakú fény (középen `color`, kifelé átlátszó).
pub fn glow(ui: &Ui, c: Pos2, radius: Vec2, color: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, color);
    let n = 48u32;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(c + vec2(a.cos() * radius.x, a.sin() * radius.y), Color32::TRANSPARENT);
    }
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// Neon keretes panel: sötét áttetsző kitöltés, elmosott fény és színátmenetes keret.
pub fn panel(ui: &Ui, rect: Rect, a: Color32, b: Color32, dir: Dir) {
    ui.painter().rect_filled(rect, 14.0, Color32::from_rgba_unmultiplied(4, 2, 8, 170));
    for (w, al) in [(9.0, 18u8), (5.0, 40)] {
        grad_border(ui, rect, 14.0, w, alpha(a, al), alpha(b, al), dir);
    }
    grad_border(ui, rect, 14.0, 2.0, a, b, dir);
}

/// Vékony, fehér keretes, áttetsző panel (tartománykezelő).
pub fn plain_panel(ui: &Ui, rect: Rect) {
    ui.painter().rect(rect, 2.0, Color32::from_rgba_unmultiplied(4, 2, 8, 120), Stroke::new(1.0, hex(0xb8b8c0)), StrokeKind::Inside);
}

/// Függőleges elválasztó sáv a panelek belsejében.
pub fn divider(ui: &Ui, rect: Rect, top: Color32, bottom: Color32) {
    ui.painter().rect_filled(rect, 5.0, hex(0x0c0812));
    grad_border(ui, rect, 5.0, 1.5, top, bottom, Dir::Down);
}

/// Fekete doboz fehér/szürke kerettel (listák, mezők háttere).
pub fn black_box(ui: &Ui, rect: Rect, border: Color32) {
    ui.painter().rect(rect, 0.0, Color32::BLACK, Stroke::new(1.5, border), StrokeKind::Inside);
}

// ---------------------------------------------------------------- gombok

#[derive(Clone, Copy)]
pub struct BtnStyle {
    pub top: Color32,
    pub bottom: Color32,
    pub border: Color32,
    pub text: Color32,
    pub size: f32,
    pub fam: Fam,
    pub radius: f32,
    /// Bal szélhez igazított szöveg (ikonos gomboknál), különben középre.
    pub left: bool,
}

impl BtnStyle {
    pub const fn new(top: u32, bottom: u32, border: u32, text: u32, size: f32) -> Self {
        Self { top: hex(top), bottom: hex(bottom), border: hex(border), text: hex(text), size, fam: Fam::Regular, radius: 4.0, left: false }
    }
    pub const fn bold(mut self) -> Self {
        self.fam = Fam::Bold;
        self
    }
    pub const fn radius(mut self, r: f32) -> Self {
        self.radius = r;
        self
    }
    pub const fn left(mut self) -> Self {
        self.left = true;
        self
    }
}

/// Főmenü: lila színátmenet, világosszürke keret.
pub const MENU: BtnStyle = BtnStyle::new(0x1d1040, 0x3b2a63, 0xb9b6c8, 0xeae8f2, 15.0).radius(6.0);
/// Telepítő: lila kitöltés, narancs keret.
pub const ORANGE_BTN: BtnStyle = BtnStyle::new(0x1f1238, 0x3a2758, 0xd8663a, 0xdcdcee, 15.0).radius(4.0);
/// Telepítő III: kék keret, cián szöveg.
pub const CYAN_BTN: BtnStyle = BtnStyle::new(0x0d1438, 0x1b2860, 0x2f78d8, 0x56d2e6, 15.0).radius(4.0);
/// Zöld keret, lila kitöltés.
pub const GREEN_BTN: BtnStyle = BtnStyle::new(0x24104a, 0x3d1f6e, 0x3ac43a, 0xe6e6f0, 16.0).radius(4.0);
/// Zöld keret, sötétkék kitöltés.
pub const GREEN_NAVY: BtnStyle = BtnStyle::new(0x0d0e40, 0x1a1c68, 0x36b836, 0xf0f0f6, 15.0).radius(4.0);
/// Arany keret, lila kitöltés, sárga szöveg (ikontémák).
pub const GOLD_BTN: BtnStyle = BtnStyle::new(0x1a0c38, 0x2c1858, 0xd8a020, 0xf2d62a, 16.0).radius(5.0);
/// Böngésző gombok: lila kitöltés, fehér keret, bal szöveg.
pub const BROWSER_BTN: BtnStyle = BtnStyle::new(0x261450, 0x3c2470, 0xd8d8e8, 0xe4e4f0, 16.0).radius(3.0).left();
/// Sötétkék gomb fehér kerettel (appok törlése).
pub const NAVY_BTN: BtnStyle = BtnStyle::new(0x2a2490, 0x0c0a48, 0xc8c8e0, 0xf0f0f8, 17.0).radius(6.0);
/// Piros gomb (WireGuard).
pub const RED_BTN: BtnStyle = BtnStyle::new(0xb02020, 0x701010, 0xd88a8a, 0xf6e6e6, 15.0).radius(3.0);
/// Kék gomb narancs kerettel (OpenVPN).
pub const BLUE_ORANGE: BtnStyle = BtnStyle::new(0x1a1a90, 0x0a0a50, 0xd89a30, 0xf0f0f8, 15.0).radius(4.0).bold();
/// Zöld kitöltésű gomb (tartománykezelő).
pub const GREEN_FILL: BtnStyle = BtnStyle::new(0x4a9a2a, 0x2a6a14, 0xa8d890, 0xf6f6f6, 14.5).radius(3.0);
/// Piros kitöltésű gomb zöld kerettel (BELÉPÉS).
pub const RED_GREEN: BtnStyle = BtnStyle::new(0xb83a3a, 0x7a1a1a, 0x3ac43a, 0xf6f6f6, 14.0).radius(3.0);
/// Sötét gomb zöld kerettel (tartomány felső sáv, driver export).
pub const DARK_GREEN: BtnStyle = BtnStyle::new(0x14081e, 0x24123a, 0x3ac43a, 0xf2f2f6, 16.0).radius(3.0);

pub fn button(ui: &mut Ui, rect: Rect, label: &str, st: &BtnStyle) -> Response {
    let resp = ui.allocate_rect(rect, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let (mut top, mut bottom) = (st.top, st.bottom);
    if hovered {
        top = lerp(top, Color32::WHITE, 0.10);
        bottom = lerp(bottom, Color32::WHITE, 0.10);
    }
    if pressed {
        std::mem::swap(&mut top, &mut bottom);
    }
    grad_fill(ui, rect, st.radius, top, bottom, Dir::Down);
    let border = if hovered { lerp(st.border, Color32::WHITE, 0.35) } else { st.border };
    ui.painter().rect_stroke(rect, st.radius, Stroke::new(1.5, border), StrokeKind::Inside);
    if st.left {
        text(ui, pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, label, st.size, st.fam, st.text);
    } else {
        text(ui, rect.center(), Align2::CENTER_CENTER, label, st.size, st.fam, st.text);
    }
    resp
}

// ---------------------------------------------------------------- kapcsoló

/// Bekapcsológomb-jel (⏻) rajzolása.
pub fn power_glyph(ui: &Ui, c: Pos2, rad: f32, color: Color32, w: f32) {
    let painter = ui.painter();
    let n = 20;
    let mut pts = Vec::new();
    for i in 0..=n {
        let a = (-60.0 + 300.0 * i as f32 / n as f32 - 90.0).to_radians();
        pts.push(c + vec2(a.cos(), a.sin()) * rad);
    }
    painter.add(Shape::line(pts, Stroke::new(w, color)));
    painter.line_segment([c - vec2(0.0, rad * 1.15), c - vec2(0.0, rad * 0.2)], Stroke::new(w, color));
}

/// ON/OFF kapcsoló az eredeti képpárral. `state`: `None` = még ismeretlen.
pub fn toggle(ui: &mut Ui, assets: &crate::assets::Assets, rect: Rect, state: Option<bool>, busy: bool) -> Response {
    let resp = ui.allocate_rect(rect, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let name = if state.unwrap_or(false) { "toggle_on" } else { "toggle_off" };
    let tint = if busy { 150 } else { 255 };
    assets.image_tint(ui, name, rect, Color32::from_white_alpha(tint));
    resp
}

// ---------------------------------------------------------------- beviteli elemek

#[derive(Clone, Copy)]
pub struct ComboStyle {
    pub fill: Color32,
    pub text: Color32,
    pub border: Color32,
    pub size: f32,
}

/// Fekete legördülő cián szöveggel (téma oldal).
pub const COMBO_CYAN: ComboStyle = ComboStyle { fill: Color32::BLACK, text: hex(0x2ad0e8), border: hex(0xd0d0d0), size: 14.0 };
/// Fekete legördülő narancs szöveggel.
pub const COMBO_ORANGE: ComboStyle = ComboStyle { fill: Color32::BLACK, text: hex(0xe8902a), border: hex(0xd0d0d0), size: 15.0 };
/// Fekete legördülő fehér szöveggel.
pub const COMBO_WHITE: ComboStyle = ComboStyle { fill: Color32::BLACK, text: hex(0xf0f0f0), border: hex(0xd0d0d0), size: 14.0 };
/// Keret és nyíl nélküli „értékcímke” legördülő.
pub const COMBO_FLAT: ComboStyle = ComboStyle { fill: Color32::TRANSPARENT, text: hex(0x8a8a94), border: Color32::TRANSPARENT, size: 21.0 };

/// Legördülő lista a minta stílusában (fehér nyíldoboz jobbra). Igaz, ha változott.
pub fn combo(ui: &mut Ui, rect: Rect, id: &str, sel: &mut usize, options: &[String], st: &ComboStyle) -> bool {
    let resp = ui.interact(rect, egui::Id::unique(("combo", id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let flat = st.border == Color32::TRANSPARENT;
    if !flat {
        ui.painter().rect(rect, 0.0, st.fill, Stroke::new(1.0, st.border), StrokeKind::Inside);
        let arrow = Rect::from_min_max(pos2(rect.right() - 17.0, rect.top() + 2.0), rect.max - vec2(2.0, 2.0));
        ui.painter().rect_filled(arrow, 0.0, hex(0xf4f4f4));
        let c = arrow.center();
        ui.painter().add(Shape::convex_polygon(
            vec![c + vec2(-3.5, -1.5), c + vec2(3.5, -1.5), c + vec2(0.0, 2.5)],
            Color32::BLACK,
            Stroke::NONE,
        ));
    }
    let shown = options.get(*sel).map(String::as_str).unwrap_or("");
    let clip = ui.painter().with_clip_rect(rect.shrink(1.0));
    let tx = if flat { rect.left() } else { rect.left() + 4.0 };
    clip.text(pos2(tx, rect.center().y), Align2::LEFT_CENTER, shown, font(st.size, Fam::Regular), st.text);
    let mut changed = false;
    egui::Popup::menu(&resp).width(rect.width().max(120.0)).show(|ui| {
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for (i, o) in options.iter().enumerate() {
                if ui.selectable_label(i == *sel, o.as_str()).clicked() {
                    *sel = i;
                    changed = true;
                    ui.close();
                }
            }
        });
    });
    changed
}

/// Fekete szövegmező fehér kerettel.
pub fn field(ui: &mut Ui, rect: Rect, value: &mut String, password: bool, hint: &str, color: Color32, size: f32) -> Response {
    ui.painter().rect(rect, 0.0, Color32::BLACK, Stroke::new(1.5, hex(0xe8e8e8)), StrokeKind::Inside);
    ui.put(
        rect.shrink(2.0),
        egui::TextEdit::singleline(value)
            .password(password)
            .hint_text(egui::RichText::new(hint).color(alpha(color, 200)))
            .text_color(color)
            .font(font(size, Fam::Regular))
            .frame(egui::Frame::NONE)
            .align(Align2::CENTER_CENTER),
    )
}

/// Csak olvasható, fekete, fehér keretes értékmező.
pub fn value_box(ui: &Ui, rect: Rect, value: &str, color: Color32) {
    ui.painter().rect(rect, 0.0, Color32::BLACK, Stroke::new(1.5, hex(0xe8e8e8)), StrokeKind::Inside);
    ui.painter().with_clip_rect(rect).text(rect.center(), Align2::CENTER_CENTER, value, font(14.0, Fam::Regular), color);
}

/// Jelölőnégyzet: fehér négyzet, mellette felirat. A teljes sor kattintható.
pub fn checkbox(ui: &mut Ui, at: Pos2, checked: &mut bool, label: &str, color: Color32, size: f32) -> Response {
    let galley_w = ui.painter().layout_no_wrap(label.to_owned(), font(size, Fam::Regular), color).size().x;
    let rect = Rect::from_min_size(at, vec2(18.0 + galley_w, 14.0));
    let resp = ui.allocate_rect(rect, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        *checked = !*checked;
    }
    let bx = Rect::from_min_size(at, vec2(13.0, 13.0));
    ui.painter().rect(bx, 0.0, if color == DIM { hex(0x707070) } else { Color32::WHITE }, Stroke::new(1.0, hex(0x404040)), StrokeKind::Inside);
    if *checked {
        let s = Stroke::new(2.0, Color32::BLACK);
        ui.painter().line_segment([bx.min + vec2(2.5, 6.5), bx.min + vec2(5.5, 10.0)], s);
        ui.painter().line_segment([bx.min + vec2(5.5, 10.0), bx.min + vec2(11.0, 3.0)], s);
    }
    ui.painter().text(at + vec2(18.0, 6.5), Align2::LEFT_CENTER, label, font(size, Fam::Regular), color);
    resp
}

/// Rádiógomb: fehér kör, kiválasztva fekete ponttal.
pub fn radio(ui: &mut Ui, at: Pos2, selected: bool, label: &str, color: Color32) -> Response {
    let w = ui.painter().layout_no_wrap(label.to_owned(), font(13.0, Fam::Bold), color).size().x;
    let rect = Rect::from_min_size(at - vec2(0.0, 7.0), vec2(20.0 + w, 14.0));
    let resp = ui.allocate_rect(rect, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let c = at + vec2(6.0, 0.0);
    ui.painter().circle(c, 6.0, Color32::WHITE, Stroke::new(1.0, hex(0x606060)));
    if selected {
        ui.painter().circle_filled(c, 3.0, Color32::BLACK);
    }
    ui.painter().text(at + vec2(18.0, 0.0), Align2::LEFT_CENTER, label, font(13.0, Fam::Bold), color);
    resp
}

/// Állapotjelző pont (piros/zöld).
pub fn led(ui: &Ui, c: Pos2, on: bool) {
    let col = if on { hex(0x22d022) } else { hex(0xf01e1e) };
    ui.painter().add(Shape::ellipse_filled(c, vec2(11.0, 8.5), col));
}

/// Görgethető, fekete, fehér keretes szövegdoboz.
pub fn scroll_text(ui: &mut Ui, rect: Rect, id: &str, body: &str, color: Color32, size: f32, center: bool) {
    black_box(ui, rect, hex(0xd8d8d8));
    let inner = rect.shrink(4.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(inner.width() - 14.0);
            let rt = egui::RichText::new(body).color(color).font(font(size, Fam::Regular));
            if center {
                ui.vertical_centered(|ui| ui.add(egui::Label::new(rt).wrap()));
            } else {
                ui.add(egui::Label::new(rt).wrap());
            }
        });
    });
}

/// Kattintható láthatatlan terület (képekre, ikonokra).
pub fn hotspot(ui: &mut Ui, rect: Rect) -> Response {
    ui.allocate_rect(rect, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand)
}
