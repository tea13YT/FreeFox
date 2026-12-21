//! Cell menü: Defender, UAC/SmartScreen, figyelmeztetések, kivételkezelő.

use egui::{Align2, Color32, Ui};

use crate::app::{self, App, Page, Tag};
use crate::art;
use crate::exec::{self, Action, psq};
use crate::kit::{self, Fam, hex, p, r};

#[derive(Default)]
pub struct State {
    loaded: bool,
    defender: Option<bool>,
    uac: Option<(bool, bool)>,
    warnings: Option<(bool, bool)>,
    tamper: Option<bool>,
    license: Option<bool>,
    pub excl_open: bool,
    exclusions: Vec<String>,
    excl_input: String,
}

const STATUS_SCRIPT: &str = "$m=Get-MpComputerStatus -ErrorAction SilentlyContinue; \
$lua=(Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System' -ErrorAction SilentlyContinue).EnableLUA; \
$ss=(Get-ItemProperty 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\System' -ErrorAction SilentlyContinue).EnableSmartScreen; \
$fw=(Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Attachments' -ErrorAction SilentlyContinue).SaveZoneInformation; \
$dn=(Get-ItemProperty 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows Defender Security Center\\Notifications' -ErrorAction SilentlyContinue).DisableNotifications; \
$lic=(Get-CimInstance SoftwareLicensingProduct -Filter \"PartialProductKey IS NOT NULL AND ApplicationID='55c92734-d682-4d71-983e-d6ec3f16059f'\" -ErrorAction SilentlyContinue | Select-Object -First 1).LicenseStatus; \
[pscustomobject]@{rt=$m.RealTimeProtectionEnabled; tamper=$m.IsTamperProtected; lua=$lua; ss=$ss; fw=$fw; dn=$dn; lic=$lic} | ConvertTo-Json -Compress";

pub fn load(app: &mut App) {
    if !exec::NATIVE {
        let st = &mut app.st.security;
        st.loaded = true;
        st.defender = Some(true);
        st.uac = Some((true, true));
        st.warnings = Some((false, false));
        st.tamper = Some(true);
        st.license = Some(true);
        return;
    }
    app.runner.job(Tag::Page(Page::Security, "status"), || exec::ps_query(STATUS_SCRIPT));
}

fn act(app: &mut App, label: &str, script: String) {
    app.set_status(format!("{label}..."), true);
    let label = label.to_owned();
    app.runner.job(Tag::Page(Page::Security, "act"), move || {
        exec::run_action(&Action::ps(script)).map(|o| format!("{label}\n{o}")).map_err(|e| format!("{label}: {e}"))
    });
}

fn load_exclusions(app: &mut App) {
    if !exec::NATIVE {
        return;
    }
    app.runner.job(Tag::Page(Page::Security, "excl"), || exec::ps_query("((Get-MpPreference).ExclusionPath | Where-Object { $_ }) -join '|'"));
}

pub fn on_result(app: &mut App, what: &str, result: Result<String, String>) {
    match what {
        "status" => {
            let st = &mut app.st.security;
            st.loaded = true;
            let Ok(out) = result else { return };
            let v = super::json_list(&out).into_iter().next().unwrap_or_default();
            let b = |k: &str| v.get(k).and_then(|x| x.as_bool());
            let n = |k: &str| v.get(k).and_then(|x| x.as_i64());
            st.defender = b("rt");
            st.tamper = b("tamper");
            st.uac = Some((n("lua") != Some(0), n("ss") != Some(0)));
            st.warnings = Some((n("fw") == Some(1), n("dn") == Some(1)));
            st.license = n("lic").map(|l| l == 1).or(Some(false));
        }
        "act" => {
            match result {
                Ok(out) => {
                    let mut lines = out.lines();
                    let label = lines.next().unwrap_or("").to_owned();
                    let tail = lines.filter(|l| !l.trim().is_empty()).last().map(|l| format!(" – {}", l.trim())).unwrap_or_default();
                    app.set_status(format!("{label}{tail}"), true);
                }
                Err(e) => app.set_status(format!("Hiba: {e}"), false),
            }
            load(app);
            load_exclusions(app);
        }
        "excl" => {
            if let Ok(out) = result {
                app.st.security.exclusions = out.trim().split('|').filter(|s| !s.is_empty()).map(String::from).collect();
            }
        }
        _ => {}
    }
}

fn status_text(ok_good: Option<bool>, partial: bool, loaded: bool) -> (&'static str, Color32) {
    match (loaded, ok_good) {
        (false, _) | (true, None) => ("Lekérés...", hex(0x8a8a94)),
        _ if partial => ("Részlegesen letiltva", hex(0xf0901a)),
        (true, Some(true)) => ("Engedélyezve", hex(0x2ab82a)),
        (true, Some(false)) => ("Letiltva", hex(0xe8203a)),
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    app::header(app, ui, 67.0);
    let (a, b) = (hex(0xe84a2a), hex(0x3a3ae8));
    let st = &app.st.security;

    // ---------------------------------------------------------------- állapot panel
    kit::panel(ui, r(20.0, 114.0, 994.0, 279.0), a, b, kit::Dir::Diag);
    let tile = r(39.0, 122.0, 192.0, 271.0);
    kit::grad_fill(ui, tile, 12.0, hex(0x2a2a30), hex(0x141418), kit::Dir::Down);
    ui.painter().rect_stroke(tile, 12.0, egui::Stroke::new(2.0, hex(0x4a4a52)), egui::StrokeKind::Inside);
    art::win_logo(ui, r(82.0, 140.0, 150.0, 205.0), hex(0x6a6a70), hex(0x5a5a60));
    let _ = &st;
    let lic = match (st.loaded, st.license) {
        (true, Some(true)) => "Aktiválva",
        (true, Some(false)) => "Nincs aktiválva",
        _ => "Lekérdezés...",
    };
    kit::text(ui, p(116.0, 238.0), Align2::CENTER_CENTER, &format!("Windows licenc\n{lic}"), 15.0, Fam::Regular, hex(0x8a8a90));
    kit::divider(ui, r(209.0, 122.0, 220.0, 271.0), hex(0x3ac43a), hex(0x6a2ad8));
    kit::divider(ui, r(770.0, 122.0, 781.0, 271.0), hex(0x3ac43a), hex(0x6a2ad8));

    let uac_partial = st.uac.map(|(l, s)| l != s).unwrap_or(false);
    let warn_partial = st.warnings.map(|(f, d)| f != d).unwrap_or(false);
    let rows = [
        ("Windows Defender valós idejű védelem:", status_text(st.defender, false, st.loaded)),
        ("UAC felügyelet és SmartScreen státusz:", status_text(st.uac.map(|(l, s)| l && s), uac_partial, st.loaded)),
        ("Fájl és Defender figyelmeztetések:", status_text(st.warnings.map(|(f, d)| !f && !d), warn_partial, st.loaded)),
        ("2H szoftverek önvédelmének állapota:", {
            match (st.loaded, st.tamper) {
                (true, Some(true)) => ("Bekapcsolva", hex(0x2ab82a)),
                (true, Some(false)) => ("Kikapcsolva", hex(0xe8203a)),
                _ => ("Lekérés...", hex(0x8a8a94)),
            }
        }),
    ];
    for (i, (label, (val, col))) in rows.iter().enumerate() {
        let y = [144.0, 174.0, 206.0, 238.0][i];
        kit::text(ui, p(270.0, y), Align2::LEFT_CENTER, label, 13.5, Fam::Regular, kit::WHITE);
        kit::text(ui, p(545.0, y), Align2::LEFT_CENTER, val, 13.5, Fam::Regular, *col);
    }
    app.assets.image_stretch(ui, "cellmenu_logo", r(782.0, 163.0, 982.0, 220.0));
    if kit::hotspot(ui, r(800.0, 170.0, 975.0, 225.0)).on_hover_text("Állapot frissítése").clicked() {
        app.st.security.loaded = false;
        load(app);
        app.refresh_tweaks();
    }

    // ---------------------------------------------------------------- kapcsolók
    kit::panel(ui, r(20.0, 320.0, 994.0, 486.0), a, b, kit::Dir::Diag);
    kit::divider(ui, r(508.0, 330.0, 519.0, 478.0), hex(0x3ac43a), hex(0x6a2ad8));
    let toggles: [(&str, f32, f32, &str); 6] = [
        ("sec_uac", 83.0, 342.0, "UAC és SmartScreen letiltása"),
        ("sec_pua", 323.0, 342.0, "Fox és Endencio önvédelme"),
        ("sec_drivers", 600.0, 342.0, "Minden driver telepítést felold."),
        ("sec_child", 835.0, 342.0, "Windows gyerekzár aktiválása"),
        ("sec_filewarn", 83.0, 427.0, "Fájl figyelmeztetések tiltása"),
        ("sec_defnotif", 323.0, 427.0, "Defender figyelmeztetések tiltása"),
    ];
    for (id, x, y, label) in toggles {
        app.toggle(ui, r(x, y, x + 86.0, y + 30.0), id);
        kit::text(ui, p(x + 46.0, y + 45.0), Align2::CENTER_CENTER, label, 13.5, Fam::Regular, kit::WHITE);
    }

    // ---------------------------------------------------------------- Defender
    kit::panel(ui, r(20.0, 530.0, 994.0, 694.0), a, b, kit::Dir::Diag);
    kit::divider(ui, r(508.0, 540.0, 519.0, 686.0), hex(0x3ac43a), hex(0x6a2ad8));
    app.assets.image(ui, "pirospajzs", r(40.0, 567.0, 132.0, 664.0));
    let gb = kit::GREEN_BTN.radius(3.0);
    if kit::button(ui, r(164.0, 544.0, 469.0, 573.0), "Windows Defender letiltása", &gb).clicked() {
        app.confirm = Some(app::Confirm {
            title: "Windows Defender letiltása".into(),
            text: "A valós idejű védelem kikapcsol. Ha a Tamper Protection be van kapcsolva, előbb azt kell kikapcsolni a Windows biztonság alkalmazásban. Folytatod?".into(),
            then: app::Pending::Run(
                "Windows Defender letiltása".into(),
                vec![Action::ps(
                    "Set-MpPreference -DisableRealtimeMonitoring $true -DisableBehaviorMonitoring $true -DisableIOAVProtection $true -DisableScriptScanning $true; if((Get-MpComputerStatus).IsTamperProtected){ 'Tamper Protection aktív – a változás nem marad meg' } else { 'valós idejű védelem kikapcsolva' }",
                )],
            ),
        });
    }
    if kit::button(ui, r(164.0, 590.0, 469.0, 619.0), "Windows Defender engedélyezése", &gb).clicked() {
        act(app, "Windows Defender engedélyezése", "Set-MpPreference -DisableRealtimeMonitoring $false -DisableBehaviorMonitoring $false -DisableIOAVProtection $false -DisableScriptScanning $false; 'védelem bekapcsolva'".into());
    }
    if kit::button(ui, r(164.0, 639.0, 330.0, 683.0), "Windows biztonság\nmegnyitása", &gb).clicked() {
        app.run("Windows biztonság", vec![Action::open("windowsdefender:")]);
    }
    if kit::button(ui, r(352.0, 639.0, 469.0, 683.0), "Beállítások\nmegnyitása", &gb).clicked() {
        app.run("Gépház", vec![Action::open("ms-settings:")]);
    }
    app.assets.image(ui, "warningHszog", r(566.0, 576.0, 646.0, 644.0));
    app.assets.image(ui, "warningHszog", r(876.0, 576.0, 956.0, 644.0));
    if kit::button(ui, r(678.0, 590.0, 844.0, 634.0), "Defender\nkivételkezelő", &gb).clicked() {
        app.st.security.excl_open = true;
        load_exclusions(app);
    }
}

/// Defender kivételek (elérési utak) kezelése.
pub fn exclusions_window(app: &mut App, ctx: &egui::Context) {
    if !app.st.security.excl_open {
        return;
    }
    let mut open = true;
    let mut add: Option<String> = None;
    let mut remove: Option<String> = None;
    egui::Window::new("Defender kivételkezelő").open(&mut open).collapsible(false).resizable(false).fixed_size([460.0, 300.0]).show(ctx, |ui| {
        ui.label(egui::RichText::new("Kizárt mappák és fájlok:").color(hex(0xe0e0e0)));
        egui::ScrollArea::vertical().max_height(190.0).show(ui, |ui| {
            if app.st.security.exclusions.is_empty() {
                ui.label(egui::RichText::new(if exec::NATIVE { "(nincs kivétel)" } else { "(szimuláció: nincs adat)" }).color(hex(0x8a8a94)));
            }
            for e in &app.st.security.exclusions {
                ui.horizontal(|ui| {
                    if ui.button("X").on_hover_text("Eltávolítás").clicked() {
                        remove = Some(e.clone());
                    }
                    ui.label(egui::RichText::new(e).color(hex(0xf0f0f0)));
                });
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut app.st.security.excl_input).hint_text("C:\\Mappa\\vagy\\fájl.exe").desired_width(330.0));
            if ui.button("Hozzáadás").clicked() && !app.st.security.excl_input.trim().is_empty() {
                add = Some(app.st.security.excl_input.trim().to_owned());
            }
        });
    });
    app.st.security.excl_open = open;
    if let Some(path) = add {
        app.st.security.excl_input.clear();
        if !exec::NATIVE {
            app.st.security.exclusions.push(path.clone());
        }
        act(app, &format!("Kivétel hozzáadva: {path}"), format!("Add-MpPreference -ExclusionPath {}", psq(&path)));
    }
    if let Some(path) = remove {
        if !exec::NATIVE {
            app.st.security.exclusions.retain(|e| e != &path);
        }
        act(app, &format!("Kivétel törölve: {path}"), format!("Remove-MpPreference -ExclusionPath {}", psq(&path)));
    }
}
