//! Reklámvédelem: 12 kapcsoló két oszlopban, alattuk böngésző gombok.

use egui::{Align2, Ui};

use crate::app::{self, App};
use crate::exec::Action;
use crate::kit::{self, Fam, hex, r};
use crate::tweaks;

const COL1: [(&str, f32); 6] = [("ads_explorer", 182.0), ("ads_settings", 242.0), ("ads_tailored", 301.0), ("ads_start", 360.0), ("ads_notif", 419.0), ("ads_bing", 481.0)];
const COL2: [(&str, f32); 6] = [("ads_welcome", 182.0), ("ads_tips", 242.0), ("ads_finish", 308.0), ("ads_lock", 361.0), ("ads_hosts", 417.0), ("ads_personal", 481.0)];

pub fn show(app: &mut App, ui: &mut Ui) {
    app::header(app, ui, 73.0);
    kit::panel(ui, r(81.0, 122.0, 942.0, 663.0), hex(0x6a22d8), hex(0x7ac80e), kit::Dir::Down);

    for (x_t, x_l, col) in [(133.0, 221.0, &COL1), (520.0, 607.0, &COL2)] {
        for (id, y) in col.iter() {
            app.toggle(ui, r(x_t, y - 16.0, x_t + 74.0, y + 15.0), id);
            kit::text(ui, kit::p(x_l, *y), Align2::LEFT_CENTER, tweaks::get(id).label, 15.0, Fam::Regular, kit::WHITE);
        }
    }

    let bs = &kit::BROWSER_BTN;
    let b = |x: f32, y: f32| r(x, y, x + 185.0, y + 44.0);
    if kit::button(ui, b(153.0, 535.0), "Firefox\nreklámvédelem", bs).clicked() {
        app.run("Firefox reklámvédelem", vec![Action::open("https://addons.mozilla.org/hu/firefox/addon/ublock-origin/")]);
    }
    if kit::button(ui, b(412.0, 535.0), "Chrome\nreklámvédelem", bs).clicked() {
        app.run("Chrome reklámvédelem", vec![Action::open("https://chromewebstore.google.com/detail/ublock-origin-lite/ddkjiahejlhfcafbddmgiahcphecmpfh")]);
    }
    if kit::button(ui, b(675.0, 535.0), "Windows Edge\ntelepítése", bs).clicked() {
        app.run("Edge telepítése", vec![super::install::winget_action("Microsoft.Edge", "Microsoft Edge", false)]);
    }
    if kit::button(ui, b(153.0, 604.0), "Firefox Nightly\nreklámvédelem", bs).clicked() {
        app.run("Firefox Nightly reklámvédelem", vec![Action::open("https://addons.mozilla.org/hu/firefox/addon/ublock-origin/")]);
    }
    if kit::button(ui, b(412.0, 604.0), "Brave böngésző\ntelepítése", bs).clicked() {
        app.run("Brave telepítése", vec![super::install::winget_action("Brave.Brave", "Brave", false)]);
    }
    if kit::button(ui, b(675.0, 604.0), "Windows Edge\neltávolítása", bs).clicked() {
        app.run_confirmed(
            "Edge eltávolítása",
            "A Microsoft Edge eltávolítása egyes rendszerfunkciókat (pl. WebView-alapú appok) érinthet. Folytatod?",
            "Edge eltávolítása",
            vec![Action::console("winget uninstall --id Microsoft.Edge --accept-source-agreements")],
        );
    }

    // ikonok a gombok jobb oldalán (eredeti SideImage képek)
    let ic = |x: f32, y: f32| r(x + 146.0, y + 4.0, x + 182.0, y + 40.0);
    app.assets.image(ui, "u2006__CButton12.SideImage", ic(153.0, 535.0)); // Firefox
    app.assets.image(ui, "u2006__CButton1.SideImage", ic(412.0, 535.0)); // Chrome
    app.assets.image(ui, "u2006__CButton5.SideImage", ic(675.0, 535.0)); // Edge
    app.assets.image(ui, "u2006__CButton3.SideImage", ic(153.0, 604.0)); // Firefox Nightly
    app.assets.image(ui, "u2006__CButton2.SideImage", ic(412.0, 604.0)); // Brave
    app.assets.image(ui, "u2006__CButton4.SideImage", ic(675.0, 604.0)); // Edge eltávolítás
}
