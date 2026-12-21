//! FoxComm eszközök: rendszer-gyorsítótárak mérete és ürítése, Firefox profilok,
//! Fox Oldalsáv és magyar szövegfelolvasó modul.

use egui::{Align2, Ui};

use crate::app::{App, Page, Tag};
use crate::exec::{self, Action};
use crate::kit::{self, Fam, hex, p, r};

#[derive(Default)]
pub struct State {
    sizes: [String; 6],
    loaded: bool,
}

/// (címke, méret-index, törlő művelet)
fn rows() -> [(&'static str, usize, Action); 6] {
    [
        (
            "A Windows TEMP könyvtár mérete:",
            0,
            Action::ps("Get-ChildItem \"$env:windir\\Temp\" -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; 'Temp tartalom törölve'"),
        ),
        (
            "Felhasználói TEMP könyvtár mérete:",
            1,
            Action::ps("Get-ChildItem $env:TEMP -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; 'Temp tartalom törölve'"),
        ),
        (
            "Ikon/Thumbnails gyorsítótár mérete:",
            2,
            Action::ps("Get-ChildItem \"$env:LOCALAPPDATA\\Microsoft\\Windows\\Explorer\" -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 800; Start-Process explorer; 'Gyorsítótár törölve'"),
        ),
        (
            "A Windows Update gyorsítótár mérete:",
            3,
            Action::ps("Stop-Service wuauserv -Force -ErrorAction SilentlyContinue; Get-ChildItem \"$env:windir\\SoftwareDistribution\\Download\" -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; Start-Service wuauserv; 'Mappa kiürítve'"),
        ),
        (
            "Prefetch mappa mérete:",
            4,
            Action::ps("Get-ChildItem \"$env:windir\\Prefetch\" -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; 'Gyorsítótár törölve'"),
        ),
        (
            "A Mozilla Firefox gyorsítótár mérete:",
            5,
            Action::ps("Get-ChildItem \"$env:LOCALAPPDATA\\Mozilla\\Firefox\\Profiles\" -Directory -ErrorAction SilentlyContinue | ForEach-Object { Get-ChildItem (Join-Path $_.FullName 'cache2') -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue }; 'Gyorsítótár törölve'"),
        ),
    ]
}

/// Gomb feliratok a cache sorokhoz (a C# szövegei szerint).
const ROW_BUTTONS: [&str; 6] = [
    "Temp tartalom törlése",
    "Gyorsítótár törlése",
    "Gyorsítótár törlése",
    "Mappa kiürítése",
    "Gyorsítótár törlése",
    "Gyorsítótár törlése",
];

const SIZE_SCRIPT: &str = "\
function Sz($p){ if(-not (Test-Path $p)){ return '0 b' }; $s=(Get-ChildItem $p -Force -Recurse -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum; if(-not $s){$s=0}; $u='b','KB','MB','GB','TB'; $i=0; while($s -ge 1024 -and $i -lt 4){$s=$s/1024;$i++}; '{0:N2} {1}' -f $s,$u[$i] }; \
$ff=@(); $ff+=Sz \"$env:LOCALAPPDATA\\Mozilla\\Firefox\\Profiles\"; \
@((Sz \"$env:windir\\Temp\"), (Sz $env:TEMP), (Sz \"$env:LOCALAPPDATA\\Microsoft\\Windows\\Explorer\"), (Sz \"$env:windir\\SoftwareDistribution\\Download\"), (Sz \"$env:windir\\Prefetch\"), $ff[0]) -join \"`n\"";

/// (gomb, ikoncsomag mappa neve)
const PROFILE_BUTTONS: [(&str, &str); 3] = [
    ("Profil mentése", "u2014__CButton6.SideImage"),
    ("Profil visszaállítása", "u2014__CButton7.SideImage"),
    ("Profil létrehozása", "u2014__CButton8.SideImage"),
];

pub fn load(app: &mut App) {
    if !exec::NATIVE {
        let st = &mut app.st.tools;
        st.sizes = ["0,00 b".into(), "0,00 b".into(), "0,00 b".into(), "0,00 b".into(), "0,00 b".into(), "0,00 b".into()];
        st.loaded = true;
        return;
    }
    app.runner.job(Tag::Page(Page::Tools, "sizes"), || exec::ps_query(SIZE_SCRIPT));
}

pub fn on_result(app: &mut App, what: &str, result: Result<String, String>) {
    if what == "sizes" {
        let st = &mut app.st.tools;
        st.loaded = true;
        if let Ok(out) = result {
            for (i, line) in out.lines().take(6).enumerate() {
                if !line.trim().is_empty() {
                    st.sizes[i] = line.trim().to_owned();
                }
            }
        }
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    crate::app::header(app, ui, 58.0);
    let (a, b) = (hex(0xe86a2a), hex(0x3a3ae8));

    // ------------------------------------------------------- gyorsítótár panel
    kit::panel(ui, r(28.0, 96.0, 998.0, 470.0), a, b, kit::Dir::Diag);
    app.assets.image_stretch(ui, "u2014__PictureBox2.Image", r(345.0, 104.0, 661.0, 143.0));
    app.assets.image(ui, "u2014__Refresh2.Image", r(44.0, 112.0, 94.0, 162.0));
    if kit::hotspot(ui, r(44.0, 112.0, 94.0, 162.0)).on_hover_text("Méretek újraszámolása").clicked() {
        load(app);
    }

    let defs = rows();
    for (i, (label, idx, action)) in defs.iter().enumerate() {
        let y = 190.0 + i as f32 * 46.0;
        kit::text(ui, p(67.0, y), Align2::LEFT_CENTER, label, 14.0, Fam::Regular, kit::WHITE);
        let size = app.st.tools.sizes.get(*idx).cloned().unwrap_or_else(|| "0,00 b".into());
        kit::text(ui, p(415.0, y), Align2::LEFT_CENTER, &size, 14.0, Fam::Regular, hex(0xe8b01a));
        app.assets.image_stretch(ui, "u2014__PictureBox5.Image", r(67.0, y + 21.0, 933.0, y + 23.0));
        if kit::button(ui, r(759.0, y - 14.0, 934.0, y + 16.0), ROW_BUTTONS[i], &kit::DARK_GREEN.radius(3.0)).clicked() {
            app.run(format!("{} {}", label.trim_end_matches(':'), ROW_BUTTONS[i]), vec![action.clone()]);
            load(app);
        }
    }

    // ------------------------------------------------------- Firefox profil panel
    kit::panel(ui, r(28.0, 490.0, 700.0, 693.0), a, b, kit::Dir::Diag);
    app.assets.image_stretch(ui, "u2014__PictureBox10.Image", r(76.0, 498.0, 501.0, 526.0));
    kit::text(ui, p(52.0, 552.0), Align2::LEFT_CENTER, "Választott profil:", 13.0, Fam::Regular, kit::WHITE);
    let profiles: Vec<String> = vec!["Nem található profil!".into()];
    let mut sel = 0usize;
    kit::combo(ui, r(160.0, 540.0, 330.0, 564.0), "profile", &mut sel, &profiles, &kit::COMBO_WHITE);
    for (i, (label, icon)) in PROFILE_BUTTONS.iter().enumerate() {
        let y = 580.0 + i as f32 * 36.0;
        if kit::button(ui, r(339.0, y, 545.0, y + 30.0), label, &kit::DARK_GREEN.radius(3.0).left()).clicked() {
            app.set_status(format!("{label}: a profil funkció az eredeti rendszerhez kötött."), false);
        }
        app.assets.image(ui, icon, r(507.0, y + 1.0, 541.0, y + 29.0));
    }

    // ------------------------------------------------------- oldalsáv panel
    kit::panel(ui, r(720.0, 490.0, 998.0, 693.0), a, b, kit::Dir::Diag);
    app.assets.image_stretch(ui, "u2014__PictureBox3.Image", r(740.0, 498.0, 978.0, 529.0));
    app.assets.image(ui, if app.state("tools_startup").unwrap_or(false) { "u2014__StartupGreen.Image" } else { "u2014__StartupRed.Image" }, r(760.0, 560.0, 853.0, 598.0));
    if kit::hotspot(ui, r(760.0, 560.0, 853.0, 598.0)).clicked() {
        let want = !app.state("tools_startup").unwrap_or(false);
        app.set_tweak("tools_startup", want);
    }
    kit::text(ui, p(806.0, 616.0), Align2::CENTER_CENTER, "Fox Oldalsáv\nBekapcsolása", 12.5, Fam::Regular, kit::WHITE);
    app.assets.image(ui, if app.state("tools_reader").unwrap_or(false) { "u2014__Szabolcs_ON.Image" } else { "u2014__Szabolcs_OFF.Image" }, r(880.0, 560.0, 973.0, 598.0));
    if kit::hotspot(ui, r(880.0, 560.0, 973.0, 598.0)).clicked() {
        let want = !app.state("tools_reader").unwrap_or(false);
        app.set_tweak("tools_reader", want);
    }
    kit::text(ui, p(926.0, 616.0), Align2::CENTER_CENTER, "Magyar\nszövegfelolvasó modul", 12.5, Fam::Regular, kit::WHITE);
}
