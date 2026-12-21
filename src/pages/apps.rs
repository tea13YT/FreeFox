//! Windows összetevők: előtelepített (Appx) csomagok eltávolítása.

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::app::{App, Page, Tag};
use crate::exec::{self, Action, psq};
use crate::kit::{self, Fam, hex, p, r};

/// Gyakran eltávolított csomagok (felirat, Appx névminta).
const COMMON: &[(&str, &str)] = &[
    ("OneDrive", "@onedrive"),
    ("Microsoft.Posta+Calendar", "microsoft.windowscommunicationsapps"),
    ("Microsoft.Todos", "Microsoft.Todos"),
    ("FaxPrinter", "@fax"),
    ("Cortana", "Microsoft.549981C3F5F10"),
    ("Getstarted", "Microsoft.Getstarted"),
    ("XboxGame", "Microsoft.Xbox*"),
    ("MicrosoftOfficeHub", "Microsoft.MicrosoftOfficeHub"),
    ("YourPhone", "Microsoft.YourPhone"),
    ("OutlookForWindows", "Microsoft.OutlookForWindows"),
    ("WindowsMaps", "Microsoft.WindowsMaps"),
    ("MicrosoftSolitaireCollection", "Microsoft.MicrosoftSolitaireCollection"),
    ("Microsoft.Bing*", "Microsoft.Bing*"),
    ("Microsoft.Zune*", "Microsoft.Zune*"),
    ("SpotifyAB.SpotifyMusic", "SpotifyAB.SpotifyMusic"),
    ("Windows.Photos", "Microsoft.Windows.Photos"),
    ("Microsoft.GetHelp", "Microsoft.GetHelp"),
    ("Microsoft.GamingApp", "Microsoft.GamingApp"),
    ("Microsoft.WindowsAlarms", "Microsoft.WindowsAlarms"),
    ("Microsoft.People", "Microsoft.People"),
    ("Microsoft.WindowsFeedbackHub", "Microsoft.WindowsFeedbackHub"),
    ("Microsoft.MicrosoftStickyNotes", "Microsoft.MicrosoftStickyNotes"),
    ("Microsoft.Microsoft3DViewer", "Microsoft.Microsoft3DViewer"),
    ("Clipchamp", "Clipchamp.Clipchamp"),
    ("Microsoft.Copilot", "Microsoft.Copilot"),
    ("Microsoft.PowerAutomateDesktop", "Microsoft.PowerAutomateDesktop"),
    ("Microsoft.WindowsSoundRecorder", "Microsoft.WindowsSoundRecorder"),
    ("Microsoft.MixedReality.Portal", "Microsoft.MixedReality.Portal"),
    ("Microsoft.Teams", "MSTeams"),
    ("Microsoft.DevHome", "Microsoft.Windows.DevHome"),
];

#[derive(Clone)]
pub struct Pkg {
    name: String,
    non_removable: bool,
    family: String,
    full: String,
}

#[derive(Default)]
pub struct State {
    checks: Vec<bool>,
    all: bool,
    pkgs: Vec<Pkg>,
    selected: Option<usize>,
    loading: bool,
    pending: Option<Vec<String>>,
}

pub fn load(app: &mut App) {
    let st = &mut app.st.apps;
    st.checks.resize(COMMON.len(), false);
    st.loading = true;
    if !exec::NATIVE {
        st.loading = false;
        st.pkgs = ["Microsoft.WindowsCalculator", "Microsoft.BingWeather", "Microsoft.ZuneMusic", "Microsoft.YourPhone", "Microsoft.WindowsStore"]
            .iter()
            .map(|n| Pkg { name: n.to_string(), non_removable: n.ends_with("Store"), family: format!("{n}_8wekyb3d8bbwe"), full: format!("{n}_1.0.0.0_x64__8wekyb3d8bbwe") })
            .collect();
        return;
    }
    app.runner.job(Tag::Page(Page::Apps, "list"), || {
        exec::ps_query("Get-AppxPackage | Sort-Object Name | Select-Object Name,NonRemovable,PackageFamilyName,PackageFullName | ConvertTo-Json -Compress")
    });
}

pub fn on_result(app: &mut App, what: &str, result: Result<String, String>) {
    match what {
        "list" => {
            let st = &mut app.st.apps;
            st.loading = false;
            st.selected = None;
            if let Ok(out) = result {
                st.pkgs = super::json_list(&out)
                    .iter()
                    .map(|v| Pkg {
                        name: super::jstr(v, "Name"),
                        non_removable: v.get("NonRemovable").and_then(|b| b.as_bool()).unwrap_or(false),
                        family: super::jstr(v, "PackageFamilyName"),
                        full: super::jstr(v, "PackageFullName"),
                    })
                    .collect();
            }
        }
        "removed" => {
            match result {
                Ok(out) => app.set_status(format!("Eltávolítás kész{}", out.lines().last().map(|l| format!(" – {}", l.trim())).unwrap_or_default()), true),
                Err(e) => app.set_status(format!("Hiba: Eltávolítás: {e}"), false),
            }
            load(app);
        }
        _ => {}
    }
}

fn remove_script(pattern: &str) -> String {
    match pattern {
        "@onedrive" => "winget uninstall --id Microsoft.OneDrive --accept-source-agreements --silent | Out-Null; 'OneDrive'".into(),
        "@fax" => "Remove-Printer -Name 'Fax' -ErrorAction SilentlyContinue; 'Fax nyomtató'".into(),
        p => format!(
            "Get-AppxPackage {pat} | Remove-AppxPackage -ErrorAction Continue; Get-AppxProvisionedPackage -Online | Where-Object DisplayName -like {pat} | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null; {pat}",
            pat = psq(p)
        ),
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    crate::app::header(app, ui, 55.0);
    app.assets.image_stretch(ui, "u2047__PictureBox2.Image", r(166.0, 84.0, 856.0, 120.0));
    if app.st.apps.checks.len() != COMMON.len() {
        app.st.apps.checks.resize(COMMON.len(), false);
    }

    // bal oldali jelölőlista
    let list = r(28.0, 130.0, 257.0, 492.0);
    kit::black_box(ui, list, hex(0xd8d8d8));
    ui.scope_builder(egui::UiBuilder::new().max_rect(list.shrink(3.0)), |ui| {
        egui::ScrollArea::vertical().id_salt("common").auto_shrink([false, false]).show(ui, |ui| {
            for (i, (label, _)) in COMMON.iter().enumerate() {
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
                let mut v = app.st.apps.checks[i];
                if kit::checkbox(ui, row.min + vec2(2.0, 2.0), &mut v, label, Color32::WHITE, 13.5).clicked() {
                    app.st.apps.checks[i] = v;
                }
            }
        });
    });
    let mut all = app.st.apps.all;
    if kit::checkbox(ui, p(32.0, 503.0), &mut all, "Az összes kijelölése", kit::DIM, 13.5).clicked() {
        app.st.apps.all = all;
        app.st.apps.checks.iter_mut().for_each(|c| *c = all);
    }

    // jobb oldali táblázat
    let grid = r(276.0, 131.0, 989.0, 492.0);
    ui.painter().rect_filled(grid, 0.0, Color32::BLACK);
    let head = Rect::from_min_size(grid.min, vec2(grid.width(), 20.0));
    ui.painter().rect_filled(head, 0.0, hex(0xf4f4f4));
    let cols = [(316.0, "Name"), (566.0, "NonRemovable"), (666.0, "PackageFamilyName")];
    for (x, t) in cols {
        ui.painter().line_segment([pos2(x, head.top()), pos2(x, head.bottom())], Stroke::new(1.0, hex(0xb8b8b8)));
        ui.painter().text(pos2(x + 7.0, head.center().y), Align2::LEFT_CENTER, t, kit::font(11.5, Fam::Regular), Color32::BLACK);
    }
    let body = Rect::from_min_max(pos2(grid.left(), head.bottom()), grid.max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
        egui::ScrollArea::vertical().id_salt("pkgs").auto_shrink([false, false]).show(ui, |ui| {
            if app.st.apps.loading {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("   Csomagok lekérdezése...").color(hex(0xa0a0a8)));
            }
            for (i, pkg) in app.st.apps.pkgs.iter().enumerate() {
                let (row, resp) = ui.allocate_exact_size(vec2(body.width() - 12.0, 22.0), Sense::click());
                let sel = app.st.apps.selected == Some(i);
                if sel {
                    ui.painter().rect_filled(row, 0.0, hex(0x1a3a8a));
                } else if resp.hovered() {
                    ui.painter().rect_filled(row, 0.0, hex(0x18182a));
                }
                ui.painter().rect_stroke(Rect::from_min_max(row.min, pos2(316.0, row.bottom())), 0.0, Stroke::new(1.0, hex(0x5a1a1a)), StrokeKind::Inside);
                if sel {
                    ui.painter().text(pos2(296.0, row.center().y), Align2::CENTER_CENTER, ">", kit::font(10.0, Fam::Regular), Color32::WHITE);
                }
                let clip = ui.painter().with_clip_rect(row);
                clip.text(pos2(323.0, row.center().y), Align2::LEFT_CENTER, &pkg.name, kit::font(12.5, Fam::Regular), Color32::WHITE);
                clip.text(pos2(573.0, row.center().y), Align2::LEFT_CENTER, if pkg.non_removable { "True" } else { "False" }, kit::font(12.5, Fam::Regular), if pkg.non_removable { hex(0xf0901a) } else { hex(0xb0b0b8) });
                clip.text(pos2(673.0, row.center().y), Align2::LEFT_CENTER, &pkg.family, kit::font(12.5, Fam::Regular), Color32::WHITE);
                for x in [566.0, 666.0] {
                    ui.painter().line_segment([pos2(x, row.top()), pos2(x, row.bottom())], Stroke::new(1.0, hex(0x5a1a1a)));
                }
                ui.painter().line_segment([row.left_bottom(), pos2(grid.right(), row.bottom())], Stroke::new(1.0, hex(0x5a1a1a)));
                if resp.clicked() {
                    app.st.apps.selected = Some(i);
                }
            }
        });
    });
    ui.painter().rect_stroke(grid, 0.0, Stroke::new(1.0, hex(0xd8d8d8)), StrokeKind::Inside);

    let sel_name = app.st.apps.selected.and_then(|i| app.st.apps.pkgs.get(i)).map(|p| p.name.clone()).unwrap_or_else(|| "<<-->>".into());
    let l = ui.painter().text(p(283.0, 509.0), Align2::LEFT_CENTER, "Kiválasztott csomag:", kit::font(13.0, Fam::Regular), hex(0xd8d8e0));
    ui.painter().text(l.right_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, sel_name, kit::font(13.0, Fam::Regular), hex(0xd8d8e0));

    if kit::button(ui, r(28.0, 526.0, 232.0, 565.0), "Kijelöltek törlése", &kit::NAVY_BTN).clicked() {
        let chosen: Vec<usize> = app.st.apps.checks.iter().enumerate().filter(|(_, c)| **c).map(|(i, _)| i).collect();
        if chosen.is_empty() {
            app.set_status("Hiba: Nincs kijelölt csomag a bal oldali listában.", false);
        } else {
            let names = chosen.iter().map(|&i| COMMON[i].0).collect::<Vec<_>>().join(", ");
            let scripts = chosen.iter().map(|&i| remove_script(COMMON[i].1)).collect();
            remove_with_reload(app, scripts, format!("Eltávolítandó: {names}"));
        }
    }
    if kit::button(ui, r(532.0, 526.0, 731.0, 565.0), "Kiválasztott törlése", &kit::NAVY_BTN).clicked() {
        match app.st.apps.selected.and_then(|i| app.st.apps.pkgs.get(i)).cloned() {
            Some(pkg) if pkg.non_removable => app.set_status(format!("Hiba: {} rendszer-csomag, nem távolítható el.", pkg.name), false),
            Some(pkg) => {
                let script = format!("Remove-AppxPackage -Package {}; {}", psq(&pkg.full), psq(&pkg.name));
                remove_with_reload(app, vec![script], format!("Eltávolítandó: {}", pkg.name));
            }
            None => app.set_status("Hiba: Válassz csomagot a jobb oldali táblázatból.", false),
        }
    }

    kit::text(
        ui,
        p(512.0, 642.0),
        Align2::CENTER_CENTER,
        "Figyelem!\nA windows előre telepített applkikációinak eltávolítása veszélyes művelet! A baloldali választó-menüben felsoroltuk, a\nleggyakrabban eltávolítandó tételeket. A jobboldali panelen ellenőrizhető,  hogy a kijelölt csomag eltávolításra került -e!\nEzen felül itt, további csomagok távolíthatók el! Kérjük, csak abban az esetben távolítson el csomagokat, ha tudja, hogy mi\naz eltávolítás következménye! Némelyik csomag, az eltávolítást követően nem állítható vissza! Legyen nagyon körültekintő!",
        14.5,
        Fam::Regular,
        hex(0xe0552a),
    );
}

/// Megerősítés, majd eltávolítás és a lista újratöltése.
fn remove_with_reload(app: &mut App, scripts: Vec<String>, what: String) {
    app.st.apps.pending = Some(scripts);
    app.confirm = Some(crate::app::Confirm {
        title: "Csomag eltávolítása".into(),
        text: format!("{what}\n\nNéhány csomag eltávolítás után nem állítható vissza. Biztosan folytatod?"),
        then: crate::app::Pending::Page(Page::Apps, "remove"),
    });
}

/// A megerősítés után hívódik.
pub fn confirmed(app: &mut App, what: &str) {
    if what != "remove" {
        return;
    }
    let Some(scripts) = app.st.apps.pending.take() else { return };
    app.set_status("Csomagok eltávolítása...", true);
    app.runner.job(Tag::Page(Page::Apps, "removed"), move || {
        let mut out = String::new();
        for s in scripts {
            out.push_str(&exec::run_action(&Action::ps(s))?);
        }
        Ok(out)
    });
}
