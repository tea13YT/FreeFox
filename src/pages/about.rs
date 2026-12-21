//! Névjegy: verzióinformációk és felhasználási feltételek (két fül).

use egui::{Align2, Color32, Stroke, StrokeKind, Ui, vec2};

use crate::app::App;
use crate::exec;
use crate::kit::{self, Fam, hex, p, r};

#[derive(Default)]
pub struct State {
    pub terms: bool,
}

/// Az eredeti súgószöveg a verzióoldal alján (oltalom.Text).
const OLTALOM: &str = "\
A 2HB FoxComm szoftvert és felhaszálói felületét, és teljes forrását\n\
védjegyek, és továbbá szerzői jogvédelem, valamint bejegyzett szellemi tulajdonjogok védik az Európai Únió országaiban, Magyarországot is beleértve!\n\
\n\
A Szoftver a 2HB Informatika Számítógépes Rendszerek Általános Szerződési feltételek hatálya alá esik!";

/// A felhasználási feltételek a mellékelt ASZF-fájlból.
const ASZF: &str = include_str!("../../assets/aszf.txt");

pub fn show(app: &mut App, ui: &mut Ui) {
    // menüsor
    let bar = r(2.0, 26.0, 1017.0, 52.0);
    ui.painter().rect_filled(bar, 0.0, hex(0x4a2408));
    for (x, label, terms) in [(18.0, "Verzió információk", false), (157.0, "Felhasználási feltételek", true)] {
        let w = ui.painter().layout_no_wrap(label.to_owned(), kit::font(13.0, Fam::Bold), Color32::WHITE).size().x;
        let rect = r(x - 6.0, 28.0, x + w + 6.0, 50.0);
        let resp = kit::hotspot(ui, rect);
        if resp.hovered() || app.st.about.terms == terms {
            ui.painter().rect_filled(rect, 2.0, if resp.hovered() { hex(0x7a4418) } else { hex(0x5e3010) });
        }
        ui.painter().text(p(x, 40.0), Align2::LEFT_CENTER, label, kit::font(13.0, Fam::Bold), hex(0xf6f6f6));
        if resp.clicked() {
            app.st.about.terms = terms;
        }
    }

    if app.st.about.terms {
        terms(ui);
    } else {
        version(app, ui);
    }
}

fn terms(ui: &mut Ui) {
    ui.painter().text(
        p(75.0, 81.0),
        Align2::LEFT_CENTER,
        "2HB FoxComm Felhasználási feltételek és adatvédelmi tájékoztató",
        kit::font(21.0, Fam::Bold),
        hex(0xc8701a),
    );
    kit::scroll_text(ui, r(170.0, 163.0, 859.0, 661.0), "terms", ASZF, hex(0xc8701a), 12.0, false);
}

fn version(app: &mut App, ui: &mut Ui) {
    let card = r(261.0, 60.0, 731.0, 697.0);
    app.assets.image_stretch(ui, "u2027__VerzioInfo.BackgroundImage", card);

    app.assets.image_stretch(ui, "u2027__PictureBox8.Image", r(285.0, 83.0, 530.0, 188.0));

    ui.painter().line_segment([p(266.0, 191.0), p(726.0, 191.0)], Stroke::new(1.0, hex(0xb8901a)));
    ui.painter().line_segment([p(266.0, 464.0), p(726.0, 464.0)], Stroke::new(1.0, hex(0xb8901a)));
    ui.painter().line_segment([p(266.0, 560.0), p(726.0, 560.0)], Stroke::new(1.0, hex(0xb8901a)));
    ui.painter().text(p(496.0, 203.0), Align2::CENTER_CENTER, "*** Verzió Információk ***", kit::font(12.0, Fam::Bold), kit::WHITE);

    let s = &app.sys;
    let user = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    let rows: [(&str, String); 12] = [
        ("Kliens verzió:", crate::APP_VERSION.to_owned()),
        ("Kliens Építési szám:", crate::BUILD.to_owned()),
        ("Kliens Kiadása:", "2025.12.05".to_owned()),
        ("Kernel Verzió:", s.kernel.clone()),
        ("Kernel Építési Szám:", s.os_build.clone()),
        ("Kernel Kiadása:", if s.edition.is_empty() { "-".into() } else { s.edition.clone() }),
        ("Kliens kódneve:", "Lunava Next".to_owned()),
        ("Kernel kódneve:", s.os_long.clone()),
        ("MID Kulcs:", "-----".to_owned()),
        ("SOP Kulcs:", "-----".to_owned()),
        ("Licensz tulajdonos:", user),
        ("Kliens Státusz:", if exec::NATIVE { "Aktív".into() } else { "Szimuláció".into() }),
    ];
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = 221.0 + i as f32 * 21.3;
        ui.painter().text(p(402.0, y), Align2::RIGHT_CENTER, *label, kit::font(11.0, Fam::Bold), kit::WHITE);
        let col = if i == 0 { hex(0x3ac43a) } else { hex(0xe8b01a) };
        ui.painter().text(p(408.0, y), Align2::LEFT_CENTER, value, kit::font(11.0, Fam::Bold), col);
    }
    app.assets.image(ui, "u2027__PictureBox7.Image", r(617.0, 261.0, 724.0, 389.0));

    ui.painter().text(p(496.0, 478.0), Align2::CENTER_CENTER, "*** Rendszerbetöltő Státusz ***", kit::font(12.0, Fam::Bold), hex(0x2ab0f0));
    let admin = app.admin;
    ui.painter().text(p(266.0, 503.0), Align2::LEFT_CENTER, "RB. Nyitása Engedélyezett:", kit::font(11.0, Fam::Bold), hex(0x8a8a94));
    ui.painter().text(p(422.0, 503.0), Align2::LEFT_CENTER, if admin { "Letiltva" } else { "Letiltva" }, kit::font(11.0, Fam::Bold), hex(0x2ab8a8));
    ui.painter().text(p(266.0, 541.0), Align2::LEFT_CENTER, "Rendszerbetöltő Állapota:", kit::font(11.0, Fam::Bold), hex(0x8a8a94));
    ui.painter().text(p(422.0, 541.0), Align2::LEFT_CENTER, "Zárt", kit::font(11.0, Fam::Bold), hex(0x2ab8a8));
    app.assets.image(ui, "u2027__blgreen.Image", r(720.0, 495.0, 747.0, 525.0));
    app.assets.image(ui, "u2027__blgreen.Image", r(720.0, 530.0, 747.0, 560.0));

    let note = r(305.0, 572.0, 727.0, 682.0);
    ui.painter().rect(note, 0.0, Color32::BLACK, Stroke::NONE, StrokeKind::Inside);
    let galley = ui.painter().layout(OLTALOM.to_owned(), kit::font(11.0, Fam::Bold), hex(0xf0e8b0), note.width() - 8.0);
    ui.painter().galley(note.min + vec2(5.0, 4.0), galley, hex(0xf0e8b0));
    app.assets.image_stretch(ui, "u2027__PictureBox11.Image", r(264.0, 556.0, 292.0, 670.0));
    app.assets.image_stretch(ui, "u2027__PictureBox9.Image", r(730.0, 556.0, 758.0, 670.0));
}
