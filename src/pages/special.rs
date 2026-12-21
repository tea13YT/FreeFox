//! Speciális beállítások: 13 kapcsoló balra, jobbra a hangvezérlő elfogás kártya.

use egui::{Align2, Ui};

use crate::app::{self, App};
use crate::art;
use crate::exec::Action;
use crate::kit::{self, Fam, hex, p, r};
use crate::tweaks;

const LIST: [(&str, f32); 13] = [
    ("sp_3d", 120.0),
    ("sp_msa", 166.0),
    ("sp_bootsnd", 211.0),
    ("sp_activity", 256.0),
    ("sp_mrt", 300.0),
    ("sp_bgapps", 349.0),
    ("sp_snap", 395.0),
    ("sp_shortcut", 442.0),
    ("sp_clip", 488.0),
    ("sp_smb1", 536.0),
    ("sp_npp", 583.0),
    ("sp_ext", 631.0),
    ("sp_hidden", 677.0),
];

pub fn show(app: &mut App, ui: &mut Ui) {
    app::header(app, ui, 62.0);

    for (i, (id, y)) in LIST.iter().enumerate() {
        app.toggle(ui, r(24.0, y - 15.0, 88.0, y + 14.0), id);
        let color = if i < 7 { kit::WHITE } else { hex(0xe8d81a) };
        let size = if i < 7 { 14.0 } else { 13.5 };
        kit::text(ui, p(99.0, *y), Align2::LEFT_CENTER, tweaks::get(id).label, size, Fam::Regular, color);
    }
    art::snap_grid(ui, r(378.0, 377.0, 488.0, 425.0));
    kit::divider(ui, r(506.0, 112.0, 517.0, 688.0), hex(0xc8a020), hex(0x6a2ad8));

    // hangvezérlő elfogás kártya
    let card = r(648.0, 115.0, 866.0, 542.0);
    ui.painter().rect_filled(card, 12.0, egui::Color32::from_rgba_unmultiplied(6, 4, 10, 220));
    kit::grad_border(ui, card, 12.0, 6.0, kit::alpha(hex(0xd88a3a), 60), kit::alpha(hex(0x6a2ad8), 60), kit::Dir::Down);
    kit::grad_border(ui, card, 12.0, 2.0, hex(0xb8743a), hex(0x5a2ac8), kit::Dir::Down);
    app.assets.image(ui, "u202a__PictureBox9.Image", r(658.0, 131.0, 860.0, 163.0));
    let amp_on = app.state("amp").unwrap_or(false);
    let speaker = if amp_on { "HANGELFOGAS_01_BE_V2" } else { "HANGELFOGAS_01_KI_V2" };
    app.assets.image(ui, speaker, r(663.0, 176.0, 853.0, 296.0));
    app.toggle(ui, r(715.0, 312.0, 805.0, 347.0), "amp");
    let l = ui.painter().text(p(681.0, 377.0), Align2::LEFT_CENTER, "Hangvezérlő elfogás:", kit::font(14.0, Fam::Regular), kit::WHITE);
    ui.painter().text(l.right_center() + egui::vec2(6.0, 0.0), Align2::LEFT_CENTER, if amp_on { "BE" } else { "KI" }, kit::font(14.0, Fam::Regular), if amp_on { kit::GREEN } else { hex(0xe82a4a) });
    kit::text(
        ui,
        p(663.0, 468.0),
        Align2::LEFT_CENTER,
        "Hangvezérlő elfogás:\nAz erősítő és hangkártya\nközötti állandó, aktív kapcsolat\nfenntartásának kényszerítése,\na hangok kezdetének levágása\nellen.",
        12.5,
        Fam::Regular,
        hex(0x9a9aa8),
    );

    if kit::button(ui, r(542.0, 571.0, 752.0, 639.0), "Hitelesítő adattároló\nmegnyitása", &kit::GREEN_BTN.left()).clicked() {
        app.run("Hitelesítő adatok kezelője", vec![Action::exe("control", &["/name", "Microsoft.CredentialManager"])]);
    }
    app.assets.image(ui, "u202a__CButton16.SideImage", r(714.0, 586.0, 750.0, 624.0));
    if kit::button(ui, r(770.0, 571.0, 982.0, 639.0), "Internetbeállítások\nKonfigurálása", &kit::GREEN_BTN.left()).clicked() {
        app.run("Internetbeállítások", vec![Action::exe("control", &["inetcpl.cpl"])]);
    }
    app.assets.image(ui, "u202a__CButton1.SideImage", r(938.0, 584.0, 980.0, 626.0));

    app.toggle(ui, r(556.0, 655.0, 620.0, 684.0), "media_ext");
    kit::text(ui, p(636.0, 669.0), Align2::LEFT_CENTER, "2HB FoxComm Kiterjeszett médiatámogatás III.™", 13.5, Fam::Bold, hex(0x2a8ae8));
}
