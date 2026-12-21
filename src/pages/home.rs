//! Főoldal: háttérkép (logó, cím, róka az eredeti képen), 12 menügomb,
//! SECTIGO jelvény, RAM/CPU mérők.

use egui::{Align2, Color32, Rect, Stroke, StrokeKind, Ui, vec2};

use crate::app::{App, Page};
use crate::kit::{self, Fam, hex, p, r};

const LEFT: [(&str, Page); 6] = [
    ("Reklámvédelem", Page::Ads),
    ("Telepítő központ", Page::Install),
    ("Téma és felület", Page::Theme),
    ("Speciális beállítások", Page::Special),
    ("Felügyeleti eszközök", Page::Admin),
    ("FoxComm eszközök", Page::Tools),
];

const RIGHT: [(&str, Page); 6] = [
    ("Cell Menü", Page::Security),
    ("Windows összetevők", Page::Apps),
    ("Hálózat és VPN", Page::Network),
    ("Tartománykezelő", Page::Domain),
    ("Driverkezelés", Page::Drivers),
    ("Névjegy", Page::About),
];

pub fn show(app: &mut App, ui: &mut Ui) {
    // felső információs sáv
    let bar = r(4.0, 28.0, 1013.0, 52.0);
    ui.painter().rect_filled(bar, 6.0, Color32::BLACK);
    kit::grad_border(ui, bar, 6.0, 1.5, hex(0xd8b020), hex(0x40b040), kit::Dir::AntiDiag);
    ui.painter().text(p(12.0, 40.0), Align2::LEFT_CENTER, "Processzor:", kit::font(13.0, Fam::Bold), hex(0xf2f2f2));
    ui.painter().text(p(99.0, 41.0), Align2::LEFT_CENTER, &app.sys.cpu_name, kit::font(12.5, Fam::Bold), hex(0x6a6a72));
    ui.painter().text(p(459.0, 40.0), Align2::LEFT_CENTER, "Rendszer:", kit::font(13.0, Fam::Bold), hex(0xf2f2f2));
    ui.painter().text(p(534.0, 41.0), Align2::LEFT_CENTER, app.sys.platform, kit::font(12.5, Fam::Bold), hex(0x6a6a72));

    // A Windows-logó, a „2HB FoxComm 5.1 Lunava Next” felirat és a róka a
    // háttérképen vannak, ezért itt nem rajzoljuk őket.

    // menügombok
    for (i, (label, page)) in LEFT.iter().enumerate() {
        let x = if i == 5 { 134.0 } else { 29.0 + 20.0 * i as f32 };
        let y = 193.0 + 80.0 * i as f32;
        if kit::button(ui, r(x, y, x + 199.0, y + 40.0), label, &kit::MENU).clicked() {
            app.go(*page);
        }
    }
    for (i, (label, page)) in RIGHT.iter().enumerate() {
        let x = 789.0 - 20.0 * i as f32;
        let y = 193.0 + 80.0 * i as f32;
        if kit::button(ui, r(x, y, x + 199.0, y + 40.0), label, &kit::MENU).clicked() {
            app.go(*page);
        }
    }

    // DESKTOP VERSION felirat képként (az eredetiben is kép)
    app.assets.image(ui, "u2012__DeskVersionIMG.Image", r(350.0, 511.0, 667.0, 550.0));

    // RAM / CPU
    meter(ui, r(213.0, 667.0, 365.0, 694.0), "RAM Használat:", &format!("{:.0}%", app.sys.ram_pct));
    meter(ui, r(652.0, 667.0, 805.0, 694.0), "CPU használat:", &format!("{:.0}%", app.sys.cpu_pct));

    // SECURED BY SECTIGO jelvény (eredeti kép)
    app.assets.image(ui, "u2012__Seclogo.Image", r(400.0, 653.0, 617.0, 706.0));

    // buildszám doboz
    let bb = r(278.0, 733.0, 740.0, 761.0);
    kit::grad_fill(ui, bb, 3.0, hex(0x0a0a30), hex(0x04041c), kit::Dir::Down);
    ui.painter().rect_stroke(bb, 3.0, Stroke::new(1.5, hex(0x4a4ab8)), StrokeKind::Inside);
    ui.painter().text(p(291.0, 747.0), Align2::LEFT_CENTER, "Windows rendszer buildszáma:", kit::font(12.5, Fam::Bold), hex(0xf2f2f2));
    ui.painter().text(p(514.0, 747.0), Align2::LEFT_CENTER, &app.sys.os_build, kit::font(12.0, Fam::Bold), hex(0x8a8a96));
    ui.painter().text(p(631.0, 747.0), Align2::LEFT_CENTER, "Kiadás:", kit::font(12.0, Fam::Bold), hex(0x8a8a96));
    let edition = if app.sys.edition.is_empty() { "-".to_string() } else { app.sys.edition.clone() };
    ui.painter().text(p(681.0, 747.0), Align2::LEFT_CENTER, &edition, kit::font(12.0, Fam::Bold), hex(0x8a8a96));

    // alsó feliratok
    ui.painter().text(p(8.0, 755.0), Align2::LEFT_CENTER, "Vivenium", kit::font(15.0, Fam::Regular), hex(0x8a8a90));
    ui.painter().text(p(1012.0, 755.0), Align2::RIGHT_CENTER, format!("Build: {}", crate::BUILD), kit::font(16.0, Fam::Regular), hex(0x8a8a90));
}

fn meter(ui: &Ui, rect: Rect, label: &str, value: &str) {
    ui.painter().rect_filled(rect, 2.0, hex(0x04041c));
    ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(2.5, hex(0x3a5ad8)));
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, hex(0x3a3a6a)));
    let l = ui.painter().text(rect.left_center() + vec2(7.0, 1.0), Align2::LEFT_CENTER, label, kit::font(13.0, Fam::Bold), hex(0xf2f2f2));
    ui.painter().text(l.right_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER, value, kit::font(12.0, Fam::Bold), hex(0x2ab0f0));
}
