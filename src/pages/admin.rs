//! Felügyeleti eszközök: energiagazdálkodás, Windows Update, mentés és visszaállítás.

use egui::{Align2, Color32, Ui};

use crate::app::{self, App, Page, Tag};
use crate::exec::{self, Action};
use crate::kit::{self, Fam, hex, p, r};

const LID: [&str; 5] = ["-- Válassz --", "Nincs teendő", "Alvó állapot", "Hibernálás", "Leállítás"];
const TIMEOUTS: [(&str, u32); 8] = [("Alapbeállítás", u32::MAX), ("1 perc", 1), ("5 perc", 5), ("10 perc", 10), ("15 perc", 15), ("30 perc", 30), ("1 óra", 60), ("KI", 0)];
const WU_MODES: [&str; 5] = [
    "Alapértelmezett (automatikus)",
    "Értesítés letöltés előtt",
    "Letöltés, értesítés telepítés előtt",
    "Ütemezett automatikus telepítés",
    "Automatikus frissítés letiltva",
];

pub struct State {
    schemes: Vec<(String, String)>,
    scheme_sel: usize,
    lid_sel: usize,
    timeout_sel: [usize; 3],
    wu_sel: usize,
    wu_info: String,
}

impl Default for State {
    fn default() -> Self {
        Self { schemes: Vec::new(), scheme_sel: 0, lid_sel: 0, timeout_sel: [0, 7, 0], wu_sel: usize::MAX, wu_info: "<< adat >>".into() }
    }
}

pub fn load(app: &mut App) {
    if !exec::NATIVE {
        app.st.admin.schemes = vec![
            ("381b4222-f694-41f0-9685-ff5bb260df2e".into(), "Kiegyensúlyozott".into()),
            ("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c".into(), "Nagy teljesítmény".into()),
        ];
        return;
    }
    app.runner.run(Tag::Page(Page::Admin, "schemes"), vec![Action::exe("powercfg", &["/list"])]);
    app.runner.job(Tag::Page(Page::Admin, "wu"), || {
        exec::ps_query("$a=Get-ItemProperty 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate\\AU' -ErrorAction SilentlyContinue; \"$($a.NoAutoUpdate)|$($a.AUOptions)\"")
    });
}

/// `powercfg /list` kimenetéből (GUID, név, aktív) hármasok – nyelvfüggetlenül.
pub fn parse_schemes(out: &str) -> Vec<(String, String, bool)> {
    let mut res = Vec::new();
    for line in out.lines() {
        let guid = line.split_whitespace().find(|w| w.len() == 36 && w.chars().all(|c| c.is_ascii_hexdigit() || c == '-'));
        let (Some(guid), Some(a), Some(b)) = (guid, line.find('('), line.rfind(')')) else { continue };
        if b > a {
            res.push((guid.to_owned(), line[a + 1..b].to_owned(), line.trim_end().ends_with('*')));
        }
    }
    res
}

pub fn on_result(app: &mut App, what: &str, result: Result<String, String>) {
    let Ok(out) = result else { return };
    let st = &mut app.st.admin;
    match what {
        "schemes" => {
            let list = parse_schemes(&out);
            st.scheme_sel = list.iter().position(|s| s.2).map(|i| i + 1).unwrap_or(0);
            st.schemes = list.into_iter().map(|(g, n, _)| (g, n)).collect();
        }
        "wu" => {
            let (no, opt) = out.trim().split_once('|').unwrap_or(("", ""));
            st.wu_sel = match (no, opt) {
                ("1", _) => 4,
                (_, "2") => 1,
                (_, "3") => 2,
                (_, "4") => 3,
                _ => 0,
            };
            st.wu_info = WU_MODES[st.wu_sel].to_owned();
        }
        _ => {}
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    app::header(app, ui, 67.0);
    let (a, b) = (hex(0xe84a2a), hex(0x3a3ae8));

    // ---------------------------------------------------------------- energia
    kit::panel(ui, r(21.0, 111.0, 997.0, 289.0), a, b, kit::Dir::Diag);
    kit::divider(ui, r(503.0, 122.0, 514.0, 277.0), hex(0xc8a020), hex(0x6a2ad8));
    app.assets.image(ui, "u2036__PictureBox6.Image", r(77.0, 131.0, 461.0, 161.0));
    app.assets.image(ui, "u2036__PictureBox8.Image", r(106.0, 170.0, 190.0, 240.0));
    app.assets.image(ui, "u2036__PictureBox9.Image", r(331.0, 170.0, 429.0, 240.0));
    kit::text(ui, p(131.0, 242.0), Align2::CENTER_CENTER, "Válassz energiasémát", 13.5, Fam::Regular, kit::WHITE);
    let schemes: Vec<String> = std::iter::once("-- Válassz --".to_owned()).chain(app.st.admin.schemes.iter().map(|s| s.1.clone())).collect();
    if kit::combo(ui, r(33.0, 258.0, 240.0, 281.0), "scheme", &mut app.st.admin.scheme_sel, &schemes, &kit::COMBO_CYAN) && app.st.admin.scheme_sel > 0 {
        let (guid, name) = app.st.admin.schemes[app.st.admin.scheme_sel - 1].clone();
        app.run(format!("Energiaséma: {name}"), vec![Action::exe("powercfg", &["/setactive", &guid])]);
    }
    kit::text(ui, p(369.0, 242.0), Align2::CENTER_CENTER, "Notebook-fedél lehajtásakor", 13.5, Fam::Regular, kit::WHITE);
    let lid: Vec<String> = LID.iter().map(|s| s.to_string()).collect();
    if kit::combo(ui, r(262.0, 258.0, 469.0, 281.0), "lid", &mut app.st.admin.lid_sel, &lid, &kit::COMBO_CYAN) && app.st.admin.lid_sel > 0 {
        let v = (app.st.admin.lid_sel - 1).to_string();
        app.run(
            format!("Fedél lecsukásakor: {}", LID[app.st.admin.lid_sel]),
            vec![
                Action::exe("powercfg", &["/setacvalueindex", "SCHEME_CURRENT", "SUB_BUTTONS", "LIDACTION", &v]),
                Action::exe("powercfg", &["/setdcvalueindex", "SCHEME_CURRENT", "SUB_BUTTONS", "LIDACTION", &v]),
                Action::exe("powercfg", &["/setactive", "SCHEME_CURRENT"]),
            ],
        );
    }

    let rows = [("Képernyő kikapcsolása:", "monitor-timeout"), ("HDD/SSD Kikapcsolása:", "disk-timeout"), ("Alvó állapotba lépés:", "standby-timeout")];
    let opts: Vec<String> = TIMEOUTS.iter().map(|t| t.0.to_string()).collect();
    for (i, (label, setting)) in rows.iter().enumerate() {
        let y = [160.0, 200.0, 241.0][i];
        kit::text(ui, p(559.0, y), Align2::LEFT_CENTER, label, 20.0, Fam::Regular, kit::WHITE);
        let sel = app.st.admin.timeout_sel[i];
        let mut st = kit::COMBO_FLAT;
        st.text = if TIMEOUTS[sel].1 == 0 { hex(0x2ab82a) } else { hex(0x8a8a94) };
        let mut s = sel;
        if kit::combo(ui, r(838.0, y - 13.0, 990.0, y + 13.0), setting, &mut s, &opts, &st) {
            app.st.admin.timeout_sel[i] = s;
            let minutes = TIMEOUTS[s].1;
            if minutes != u32::MAX {
                let m = minutes.to_string();
                app.run(
                    format!("{} {}", label.trim_end_matches(':'), TIMEOUTS[s].0),
                    vec![Action::exe("powercfg", &["/change", &format!("{setting}-ac"), &m]), Action::exe("powercfg", &["/change", &format!("{setting}-dc"), &m])],
                );
            }
        }
    }
    app.assets.image(ui, "u2036__PictureBox11.Image", r(890.0, 193.0, 936.0, 228.0));
    if kit::hotspot(ui, r(884.0, 184.0, 918.0, 218.0)).on_hover_text("Részletes energiabeállítások").clicked() {
        app.run("Energiagazdálkodási lehetőségek", vec![Action::exe("control", &["powercfg.cpl"])]);
    }

    // ---------------------------------------------------------------- windows update
    kit::panel(ui, r(21.0, 320.0, 997.0, 498.0), a, b, kit::Dir::Diag);
    kit::divider(ui, r(503.0, 332.0, 514.0, 487.0), hex(0xc8a020), hex(0x6a2ad8));
    app.assets.image(ui, "u2036__PictureBox7.Image", r(77.0, 348.0, 461.0, 380.0));
    app.assets.image(ui, "u2036__PictureBox10.Image", r(117.0, 387.0, 177.0, 430.0));
    kit::text(ui, p(136.0, 432.0), Align2::CENTER_CENTER, "Windows Update üzemmód", 13.5, Fam::Regular, hex(0xe8d8a8));
    let modes: Vec<String> = WU_MODES.iter().map(|s| s.to_string()).collect();
    let mut wu = app.st.admin.wu_sel;
    if kit::combo(ui, r(33.0, 445.0, 240.0, 468.0), "wu", &mut wu, &modes, &kit::COMBO_CYAN) {
        app.st.admin.wu_sel = wu;
        app.st.admin.wu_info = WU_MODES[wu].to_owned();
        let k = "'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate\\AU'";
        let s = match wu {
            0 => format!("Remove-ItemProperty {k} -Name NoAutoUpdate,AUOptions -ErrorAction SilentlyContinue"),
            4 => format!("if(!(Test-Path {k})){{New-Item {k} -Force|Out-Null}}; Set-ItemProperty {k} NoAutoUpdate 1 -Type DWord"),
            n => format!(
                "if(!(Test-Path {k})){{New-Item {k} -Force|Out-Null}}; Remove-ItemProperty {k} -Name NoAutoUpdate -ErrorAction SilentlyContinue; Set-ItemProperty {k} AUOptions {} -Type DWord",
                n + 1
            ),
        };
        app.run(format!("Windows Update: {}", WU_MODES[wu]), vec![Action::ps(s)]);
    }
    kit::text(ui, p(33.0, 486.0), Align2::LEFT_CENTER, &format!("info: {}", app.st.admin.wu_info), 12.5, Fam::Regular, kit::WHITE);

    app.toggle(ui, r(320.0, 400.0, 424.0, 437.0), "wu_drivers");
    kit::text(ui, p(372.0, 463.0), Align2::CENTER_CENTER, "Windows Update\nDriverek auto telepítése", 13.5, Fam::Regular, kit::WHITE);
    if kit::button(ui, r(554.0, 339.0, 740.0, 383.0), "Frissítési előzmények\nmegjelenítése terminalban", &kit::ORANGE_BTN.radius(3.0)).clicked() {
        app.run(
            "Frissítési előzmények",
            vec![Action::ps_console("Get-HotFix | Sort-Object InstalledOn -Descending | Format-Table HotFixID,Description,InstalledOn -AutoSize")],
        );
    }
    if kit::button(ui, r(786.0, 339.0, 972.0, 383.0), "Win Update megnyitása", &kit::ORANGE_BTN.radius(3.0)).clicked() {
        app.run("Windows Update", vec![Action::open("ms-settings:windowsupdate")]);
    }
    app.toggle(ui, r(597.0, 400.0, 701.0, 437.0), "wu_feature");
    kit::text(ui, p(649.0, 466.0), Align2::CENTER_CENTER, "Windows Főverzió\nFrissítésének Letiltása", 13.5, Fam::Regular, kit::WHITE);
    if kit::button(ui, r(786.0, 436.0, 972.0, 480.0), "Frissítés telepítése\nmanuálisan", &kit::ORANGE_BTN.radius(3.0)).clicked() {
        app.run("Frissítések keresése", vec![Action::open("ms-settings:windowsupdate-action")]);
    }

    // ---------------------------------------------------------------- mentés
    kit::panel(ui, r(21.0, 530.0, 997.0, 690.0), a, b, kit::Dir::Diag);
    kit::divider(ui, r(503.0, 541.0, 514.0, 679.0), hex(0xc8a020), hex(0x6a2ad8));
    app.assets.image(ui, "u2036__PictureBox4.Image", r(79.0, 550.0, 463.0, 584.0));
    app.toggle(ui, r(94.0, 591.0, 166.0, 623.0), "bk_restore");
    kit::text(ui, p(131.0, 638.0), Align2::CENTER_CENTER, "Windows Biztonsági mentés", 12.0, Fam::Regular, kit::WHITE);
    if kit::button(ui, r(33.0, 650.0, 223.0, 680.0), "Windows BM. beállítások", &kit::ORANGE_BTN).clicked() {
        app.run("Biztonsági mentés beállításai", vec![Action::spawn("sdclt.exe", &[])]);
    }
    if kit::button(ui, r(243.0, 594.0, 468.0, 623.0), "Visszaállítási pont létrehozása", &kit::ORANGE_BTN).clicked() {
        app.run(
            "Visszaállítási pont",
            vec![Action::ps("Checkpoint-Computer -Description '2HB FoxComm' -RestorePointType MODIFY_SETTINGS; 'létrehozva'")],
        );
    }
    if kit::button(ui, r(243.0, 650.0, 468.0, 680.0), "A rendszer visszaállítása", &kit::ORANGE_BTN).clicked() {
        app.run("Rendszer-visszaállítás", vec![Action::spawn("rstrui.exe", &[])]);
    }
    if kit::button(ui, r(554.0, 596.0, 740.0, 628.0), "ADW Cleaner indítása", &kit::ORANGE_BTN).clicked() {
        app.run("AdwCleaner", vec![super::install::winget_action("Malwarebytes.AdwCleaner", "AdwCleaner", false)]);
    }
    app.toggle(ui, r(808.0, 572.0, 912.0, 611.0), "net_ping");
    kit::text(ui, p(858.0, 641.0), Align2::CENTER_CENTER, "Gép pingelhetőség\nEngedélyezése", 13.5, Fam::Regular, kit::WHITE);
    let _ = Color32::WHITE;
}

#[cfg(test)]
mod tests {
    use super::parse_schemes;

    #[test]
    fn parses_powercfg_list_any_language() {
        let out = "Energiaséma GUID azonosítója: 381b4222-f694-41f0-9685-ff5bb260df2e  (Kiegyensúlyozott) *\n\
                   Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)\n";
        let s = parse_schemes(out);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].1, "Kiegyensúlyozott");
        assert!(s[0].2);
        assert!(!s[1].2);
        assert_eq!(s[1].0, "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c");
    }
}
