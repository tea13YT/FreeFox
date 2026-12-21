//! Téma és felület: sötét mód, ikontémák, egérmutatók, meghajtóikonok,
//! hangséma, háttérkép, rendszerbetű, jobb-klikk menü bővítések.

use egui::{Align2, Ui, vec2};

use crate::app::{self, App, Page, Tag};
use crate::art;
use crate::exec::{self, Action, psq};
use crate::kit::{self, Fam, hex, p, r};

const ROLES: [(&str, &str); 4] = [("Mutató", "Arrow"), ("Munkafolyamat", "AppStarting"), ("Elfoglalt", "Wait"), ("Link/kéz", "Hand")];

const DRIVE_ICONS: [(&str, &str); 6] = [
    ("HDD-SSD1", "%SystemRoot%\\System32\\shell32.dll,8"),
    ("USB / cserélhető", "%SystemRoot%\\System32\\shell32.dll,7"),
    ("CD / DVD", "%SystemRoot%\\System32\\shell32.dll,11"),
    ("Hálózati", "%SystemRoot%\\System32\\shell32.dll,9"),
    ("RAM lemez", "%SystemRoot%\\System32\\shell32.dll,12"),
    ("Alapértelmezett", ""),
];

const SOUND: [&str; 3] = ["Beállítás módosítása", "Windows alapértelmezett", "Nincs hang"];
const FONTS: [&str; 6] = ["Beállítás módosítása", "Alapértelmezett (Segoe UI)", "Tahoma", "Verdana", "Arial", "Calibri"];
const TEST_SOUNDS: [&str; 4] = ["tada.wav", "chimes.wav", "Windows Notify System Generic.wav", "Windows Exclamation.wav"];

/// (gomb, ikoncsomag mappa neve, ikon-kép, x, y)
const ICON_THEMES: [(&str, &str, &str, f32, f32); 6] = [
    ("Windows 11 ikonok", "", "u2029__CButton10.SideImage", 543.0, 136.0),
    ("Windows 98 ikonok", "win98", "u2029__CButton18.SideImage", 778.0, 136.0),
    ("Windows 7 ikonok", "win7", "u2029__CButton12.SideImage", 543.0, 180.0),
    ("FoxComm 3 ikonok", "freefox1", "u2029__CButton13.SideImage", 778.0, 180.0),
    ("Windows XP ikonok", "winxp", "u2029__CButton15.SideImage", 543.0, 223.0),
    ("FoxComm 4/5 Ikonok", "freefox2", "u2029__CButton11.SideImage", 778.0, 223.0),
];

pub struct State {
    cursors: Vec<String>,
    cursor_sel: [usize; 4],
    drives: Vec<String>,
    drive_sel: usize,
    icon_sel: usize,
    sound_sel: usize,
    walls: Vec<(String, String)>,
    wall_sel: usize,
    font_sel: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            cursors: vec!["Default".into()],
            cursor_sel: [0; 4],
            drives: vec!["C".into()],
            drive_sel: 0,
            icon_sel: 0,
            sound_sel: 0,
            walls: Vec::new(),
            wall_sel: 0,
            font_sel: 0,
        }
    }
}

pub fn load(app: &mut App) {
    if !exec::NATIVE {
        let st = &mut app.st.theme;
        st.cursors.extend(["aero_arrow.cur", "aero_working.ani", "aero_busy.ani", "aero_link.cur"].map(String::from));
        st.drives = ["C", "D", "E"].map(String::from).to_vec();
        st.walls = vec![("img0.jpg".into(), "C:\\Windows\\Web\\Wallpaper\\Windows\\img0.jpg".into())];
        return;
    }
    app.runner.job(Tag::Page(Page::Theme, "lists"), || {
        exec::ps_query(
            "$c=(Get-ChildItem \"$env:windir\\Cursors\" -Include *.cur,*.ani -Recurse -ErrorAction SilentlyContinue | ForEach-Object Name) -join '|'; \
             $d=(Get-PSDrive -PSProvider FileSystem | ForEach-Object Name) -join '|'; \
             $w=(Get-ChildItem \"$env:windir\\Web\\Wallpaper\" -Include *.jpg,*.png -Recurse -ErrorAction SilentlyContinue | ForEach-Object FullName) -join '|'; \
             \"$c`n$d`n$w\"",
        )
    });
}

pub fn on_result(app: &mut App, what: &str, result: Result<String, String>) {
    if what != "lists" {
        return;
    }
    let Ok(out) = result else { return };
    let mut lines = out.lines();
    let split = |s: Option<&str>| s.unwrap_or("").split('|').filter(|x| !x.trim().is_empty()).map(|x| x.trim().to_owned()).collect::<Vec<_>>();
    let st = &mut app.st.theme;
    st.cursors = std::iter::once("Default".to_owned()).chain(split(lines.next())).collect();
    let drives = split(lines.next());
    if !drives.is_empty() {
        st.drives = drives;
    }
    st.walls = split(lines.next())
        .into_iter()
        .map(|path| {
            let name = path.rsplit('\\').next().unwrap_or(&path).to_owned();
            (name, path)
        })
        .collect();
}

/// user32!SystemParametersInfo meghívása PowerShellből.
const SPI: &str = "Add-Type -Name W -Namespace FF -MemberDefinition '[DllImport(\"user32.dll\", CharSet=CharSet.Unicode)] public static extern bool SystemParametersInfo(int a,int b,string c,int d);';";

fn restart_explorer() -> Action {
    Action::ps("Stop-Process -Name explorer -Force; Start-Sleep -Milliseconds 800; if(-not (Get-Process explorer -ErrorAction SilentlyContinue)){ Start-Process explorer }")
}

fn drive_icon_script(letters: &[String], icon: &str) -> String {
    let mut s = String::new();
    for l in letters {
        let key = format!("HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\DriveIcons\\{l}");
        if icon.is_empty() {
            s.push_str(&format!("Remove-Item {} -Recurse -ErrorAction SilentlyContinue;", psq(&key)));
        } else {
            let k = format!("{key}\\DefaultIcon");
            s.push_str(&format!("if(!(Test-Path {k})){{New-Item {k} -Force|Out-Null}}; Set-Item {k} -Value {};", psq(icon), k = psq(&k)));
        }
    }
    s
}

fn apply_icon_theme(app: &mut App, label: &str, folder: &str) {
    if folder.is_empty() {
        app.run(
            "Windows 11 alapértelmezett ikonok",
            vec![
                Action::ps("Remove-Item 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Icons' -Recurse -ErrorAction SilentlyContinue; Remove-Item 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\DriveIcons' -Recurse -ErrorAction SilentlyContinue; ie4uinit.exe -show"),
                restart_explorer(),
            ],
        );
        return;
    }
    let dir = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("iconpacks").join(folder)));
    let Some(dir) = dir.filter(|d| d.is_dir() || !exec::NATIVE) else {
        app.set_status(format!("Hiba: Ikoncsomag nem található: iconpacks\\{folder} (folder.ico, drive.ico, computer.ico)"), false);
        return;
    };
    let ico = |n: &str| dir.join(n).display().to_string();
    let script = format!(
        "$k='HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Icons'; if(!(Test-Path $k)){{New-Item $k -Force|Out-Null}}; \
         foreach($p in @(@('3',{f}),@('4',{f}),@('8',{d}),@('15',{c}))){{ if(Test-Path $p[1]){{ Set-ItemProperty $k $p[0] $p[1] }} }}; ie4uinit.exe -show",
        f = psq(&ico("folder.ico")),
        d = psq(&ico("drive.ico")),
        c = psq(&ico("computer.ico")),
    );
    app.run(label.to_owned(), vec![Action::ps(script), restart_explorer()]);
}

fn fox_mini(app: &App, ui: &Ui, right: f32, cy: f32) {
    app.assets.image(ui, "u2029__CButton5.SideImage", egui::Rect::from_center_size(p(right - 17.0, cy), vec2(30.0, 30.0)));
}

pub fn show(app: &mut App, ui: &mut Ui) {
    app::header(app, ui, 62.0);
    let (oa, ob) = (hex(0xe8572a), hex(0x3048e0));

    // ---------------------------------------------------------------- 1. panel
    kit::panel(ui, r(25.0, 100.0, 998.0, 266.0), oa, ob, kit::Dir::Diag);
    kit::divider(ui, r(508.0, 110.0, 518.0, 258.0), hex(0xc8a020), hex(0x6a2ad8));
    app.toggle(ui, r(83.0, 117.0, 167.0, 148.0), "th_dark");
    kit::text(ui, p(124.0, 168.0), Align2::CENTER_CENTER, "Sötét téma", 13.5, Fam::Regular, kit::WHITE);
    if kit::button(ui, r(42.0, 180.0, 209.0, 213.0), "SIB Telepítése", &kit::GREEN_BTN.left()).clicked() {
        app.run("StartAllBack telepítése", vec![super::install::winget_action("StartIsBack.StartAllBack", "StartAllBack", app.st.install.silent)]);
    }
    app.assets.image(ui, "u2029__CButton1.SideImage", r(168.0, 182.0, 206.0, 211.0));
    if kit::button(ui, r(31.0, 224.0, 226.0, 256.0), "Képernyőkímélők beállítása", &egui_size(kit::GREEN_BTN, 13.5)).clicked() {
        app.run("Képernyőkímélő beállítások", vec![Action::exe("control", &["desk.cpl,,@screensaver"])]);
    }
    let fox_btn = kit::GREEN_BTN.left();
    if kit::button(ui, r(243.0, 126.0, 478.0, 157.0), "2HB UX-Theme patch", &fox_btn).clicked() {
        app.run("UX-Theme patch letöltőoldala", vec![Action::open("https://mhoefs.eu/software_uxtheme.php?lang=en")]);
    }
    fox_mini(app, ui, 478.0, 141.0);
    if kit::button(ui, r(243.0, 174.0, 478.0, 205.0), "2HB UX-Theme telepít", &fox_btn).clicked() {
        app.run("Témák mappa megnyitása", vec![Action::open("%WINDIR%\\Resources\\Themes")]);
    }
    fox_mini(app, ui, 478.0, 189.0);
    if kit::button(ui, r(243.0, 222.0, 478.0, 254.0), "Témakezelő menyitása", &fox_btn).clicked() {
        app.run("Témakezelő", vec![Action::open("ms-settings:themes")]);
    }
    fox_mini(app, ui, 478.0, 238.0);

    kit::text(ui, p(774.0, 115.0), Align2::CENTER_CENTER, "Rendszer ikontéma kiválasztása", 13.5, Fam::Regular, kit::WHITE);
    for (label, folder, icon, x, y) in ICON_THEMES {
        let rect = r(x, y, x + 211.0, y + 31.0);
        if kit::button(ui, rect, label, &kit::GOLD_BTN.left()).clicked() {
            apply_icon_theme(app, label, folder);
        }
        app.assets.image(ui, icon, r(x + 172.0, y + 2.0, x + 204.0, y + 29.0));
    }

    // ---------------------------------------------------------------- 2. panel
    kit::panel(ui, r(25.0, 305.0, 998.0, 470.0), oa, ob, kit::Dir::Diag);
    kit::divider(ui, r(508.0, 316.0, 518.0, 462.0), hex(0xc8a020), hex(0x6a2ad8));
    let cursor_opts = app.st.theme.cursors.clone();
    for (i, (label, _)) in ROLES.iter().enumerate() {
        let cx = [81.0, 185.0, 287.0, 391.0][i];
        kit::text(ui, p(cx, 338.0), Align2::CENTER_CENTER, label, 13.0, Fam::Regular, kit::WHITE);
        art::cursor_preview(ui, r(cx - 31.0, 355.0, cx + 32.0, 410.0), i);
        let x0 = [42.0, 146.0, 249.0, 351.0][i];
        kit::combo(ui, r(x0, 427.0, x0 + 80.0, 451.0), &format!("cur{i}"), &mut app.st.theme.cursor_sel[i], &cursor_opts, &kit::COMBO_CYAN);
    }
    let save = r(445.0, 368.0, 492.0, 412.0);
    app.assets.image(ui, "u2029__SaveCursors.Image", save);
    if kit::hotspot(ui, save).on_hover_text("Egérmutatók alkalmazása").clicked() {
        let mut s = String::from("$k='HKCU:\\Control Panel\\Cursors';");
        for (i, (_, role)) in ROLES.iter().enumerate() {
            let sel = app.st.theme.cursor_sel[i];
            let v = if sel == 0 { String::new() } else { format!("%SystemRoot%\\Cursors\\{}", cursor_opts[sel]) };
            s.push_str(&format!("Set-ItemProperty $k {} {} -Type ExpandString;", psq(role), psq(&v)));
        }
        s.push_str(SPI);
        s.push_str("[FF.W]::SystemParametersInfo(0x57,0,$null,3)|Out-Null");
        app.run("Egérmutatók alkalmazása", vec![Action::ps(s)]);
    }

    kit::text(ui, p(666.0, 337.0), Align2::CENTER_CENTER, "Meghajtók ikonjainak kiválasztása", 13.5, Fam::Regular, kit::WHITE);
    let drives = app.st.theme.drives.clone();
    kit::combo(ui, r(558.0, 358.0, 622.0, 380.0), "drive", &mut app.st.theme.drive_sel, &drives, &kit::COMBO_WHITE);
    let icons: Vec<String> = DRIVE_ICONS.iter().map(|(n, _)| n.to_string()).collect();
    kit::combo(ui, r(641.0, 358.0, 772.0, 380.0), "dicon", &mut app.st.theme.icon_sel, &icons, &kit::COMBO_WHITE);
    art::win_tile(ui, r(797.0, 323.0, 865.0, 380.0));
    if kit::button(ui, r(880.0, 337.0, 974.0, 366.0), "Beállít", &kit::GOLD_BTN.radius(4.0)).clicked() {
        let st = &app.st.theme;
        let letter = vec![drives.get(st.drive_sel).cloned().unwrap_or_else(|| "C".into())];
        let (name, icon) = DRIVE_ICONS[st.icon_sel];
        app.run(format!("{}: meghajtóikon → {name}", letter[0]), vec![Action::ps(drive_icon_script(&letter, icon)), Action::exe("ie4uinit.exe", &["-show"])]);
    }
    app.toggle(ui, r(547.0, 400.0, 631.0, 431.0), "th_aero");
    kit::text(ui, p(590.0, 451.0), Align2::CENTER_CENTER, "Fox Aero-Mod", 13.5, Fam::Regular, hex(0xe8d81a));
    if kit::button(ui, r(667.0, 420.0, 862.0, 450.0), "FoxComm *MI Téma", &kit::GREEN_BTN).on_hover_text("A kiválasztott ikon minden meghajtóra").clicked() {
        let (name, icon) = DRIVE_ICONS[app.st.theme.icon_sel];
        app.run(format!("Minden meghajtóikon → {name}"), vec![Action::ps(drive_icon_script(&drives, icon)), Action::exe("ie4uinit.exe", &["-show"])]);
    }

    // ---------------------------------------------------------------- 3. panel
    kit::panel(ui, r(25.0, 510.0, 998.0, 676.0), oa, ob, kit::Dir::Diag);
    kit::divider(ui, r(506.0, 520.0, 516.0, 666.0), hex(0xc8a020), hex(0x6a2ad8));
    kit::text(ui, p(146.0, 534.0), Align2::CENTER_CENTER, "Válassz rendszerhang-témát!", 13.5, Fam::Regular, kit::WHITE);
    let sounds: Vec<String> = SOUND.iter().map(|s| s.to_string()).collect();
    if kit::combo(ui, r(54.0, 546.0, 226.0, 569.0), "sound", &mut app.st.theme.sound_sel, &sounds, &kit::COMBO_CYAN) && app.st.theme.sound_sel > 0 {
        let scheme = if app.st.theme.sound_sel == 1 { ".Default" } else { ".None" };
        let s = format!(
            "$sch='{scheme}'; Set-ItemProperty 'HKCU:\\AppEvents\\Schemes' '(default)' $sch; \
             Get-ChildItem 'HKCU:\\AppEvents\\Schemes\\Apps' | Get-ChildItem | ForEach-Object {{ \
               $cur=Join-Path $_.PSPath '.Current'; $src=Join-Path $_.PSPath '.Default'; \
               $v= if($sch -eq '.None'){{''}} elseif(Test-Path $src){{(Get-ItemProperty $src).'(default)'}} else {{''}}; \
               if(!(Test-Path $cur)){{New-Item $cur -Force|Out-Null}}; Set-Item $cur -Value $v }}"
        );
        app.run(format!("Hangséma: {}", SOUND[app.st.theme.sound_sel]), vec![Action::ps(s)]);
    }
    kit::text(ui, p(379.0, 534.0), Align2::CENTER_CENTER, "Válassz háttérképet", 13.5, Fam::Regular, kit::WHITE);
    let walls: Vec<String> = std::iter::once("Beállítás módosítása".to_owned()).chain(app.st.theme.walls.iter().map(|w| w.0.clone())).collect();
    if kit::combo(ui, r(293.0, 546.0, 465.0, 569.0), "wall", &mut app.st.theme.wall_sel, &walls, &kit::COMBO_CYAN) && app.st.theme.wall_sel > 0 {
        let (name, path) = app.st.theme.walls[app.st.theme.wall_sel - 1].clone();
        let s = format!("{SPI}[FF.W]::SystemParametersInfo(0x14,0,{},3)|Out-Null", psq(&path));
        app.run(format!("Háttérkép: {name}"), vec![Action::ps(s)]);
    }
    kit::text(ui, p(383.0, 600.0), Align2::CENTER_CENTER, "Válassz rendszerbetűt!", 13.5, Fam::Regular, kit::WHITE);
    let fonts: Vec<String> = FONTS.iter().map(|s| s.to_string()).collect();
    let mut fsel = app.st.theme.font_sel;
    if kit::combo(ui, r(293.0, 614.0, 465.0, 637.0), "font", &mut fsel, &fonts, &kit::COMBO_CYAN) && fsel > 0 {
        app.st.theme.font_sel = fsel;
        let (title, s) = font_script(fsel);
        app.run_confirmed("Rendszerbetű", "A rendszerbetű cseréje kijelentkezés után lép életbe. Folytatod?", title, vec![Action::ps(s)]);
    }
    for (i, l) in ["A", "B", "C", "D"].iter().enumerate() {
        let x = 61.0 + 42.5 * i as f32;
        if kit::button(ui, r(x, 602.0, x + 34.0, 626.0), l, &kit::GREEN_BTN.radius(3.0)).clicked() {
            let s = format!("(New-Object Media.SoundPlayer (Join-Path \"$env:windir\\Media\" {})).PlaySync()", psq(TEST_SOUNDS[i]));
            app.run(format!("Hangteszt {l}"), vec![Action::ps(s)]);
        }
    }
    kit::text(ui, p(141.0, 639.0), Align2::CENTER_CENTER, "Hang tesztelése", 13.5, Fam::Regular, kit::WHITE);
    checkbox_tweak(app, ui, p(32.0, 650.0), "th_locksounds", "zárolási hangok bekapcsolása");
    checkbox_tweak(app, ui, p(265.0, 650.0), "th_lockwall", "Háttérkép a zárképernyőn");

    let jcm: [(&str, f32, f32, &str, egui::Color32); 6] = [
        ("jcm_cmd", 557.0, 522.0, "CMD nyitás *JCM", kit::WHITE),
        ("jcm_net", 697.0, 522.0, "Hálózati kapcs. *JCM", kit::WHITE),
        ("jcm_apps", 853.0, 522.0, "App mappa nyitása *JCM", kit::WHITE),
        ("jcm_fox", 557.0, 609.0, "Fox indítása *JCM", kit::WHITE),
        ("jcm_vol", 697.0, 609.0, "Hang vezérlője *JCM", kit::WHITE),
        ("th_seconds", 853.0, 604.0, "Óra másodpercek", hex(0xe8d81a)),
    ];
    for (id, x, y, label, col) in jcm {
        app.toggle(ui, r(x, y, x + 84.0, y + 31.0), id);
        kit::text(ui, p(x + 46.0, y + 49.0), Align2::CENTER_CENTER, label, 13.0, Fam::Regular, col);
    }

    kit::text(ui, p(719.0, 714.0), Align2::LEFT_CENTER, "*JCM = Jobb click menü", 13.0, Fam::Regular, kit::WHITE);
    kit::text(ui, p(719.0, 740.0), Align2::LEFT_CENTER, "*MI = Meghajtó Ikon", 13.0, Fam::Regular, kit::WHITE);
    let rf = r(920.0, 686.0, 968.0, 734.0);
    app.assets.image(ui, "u2029__rf.Image", rf);
    let resp = kit::hotspot(ui, r(880.0, 686.0, 1012.0, 762.0));
    kit::text(ui, p(944.0, 752.0), Align2::CENTER_CENTER, "Mentés és frissítés", 13.0, Fam::Regular, if resp.hovered() { hex(0xffffff) } else { kit::WHITE });
    if resp.clicked() {
        app.run("Intéző újraindítása", vec![restart_explorer()]);
        app.refresh_tweaks();
    }
}

fn checkbox_tweak(app: &mut App, ui: &mut Ui, at: egui::Pos2, id: &'static str, label: &str) {
    let mut on = app.state(id).unwrap_or(false);
    let busy = app.busy.contains(id);
    let color = if on { kit::WHITE } else { kit::DIM };
    if kit::checkbox(ui, at, &mut on, label, color, 13.0).clicked() && !busy {
        app.set_tweak(id, on);
    }
}

fn egui_size(mut st: kit::BtnStyle, size: f32) -> kit::BtnStyle {
    st.size = size;
    st
}

/// Rendszerbetű csere a Segoe UI helyettesítésével (vagy visszaállítás).
fn font_script(sel: usize) -> (String, String) {
    const FACES: [(&str, &str); 7] = [
        ("Segoe UI (TrueType)", "segoeui.ttf"),
        ("Segoe UI Bold (TrueType)", "segoeuib.ttf"),
        ("Segoe UI Bold Italic (TrueType)", "segoeuiz.ttf"),
        ("Segoe UI Italic (TrueType)", "segoeuii.ttf"),
        ("Segoe UI Light (TrueType)", "segoeuil.ttf"),
        ("Segoe UI Semibold (TrueType)", "seguisb.ttf"),
        ("Segoe UI Symbol (TrueType)", "seguisym.ttf"),
    ];
    let fk = "'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Fonts'";
    let sk = "'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\FontSubstitutes'";
    let mut s = String::new();
    if sel == 1 {
        for (face, file) in FACES {
            s.push_str(&format!("Set-ItemProperty {fk} {} {};", psq(face), psq(file)));
        }
        s.push_str(&format!("Remove-ItemProperty {sk} 'Segoe UI' -ErrorAction SilentlyContinue"));
        ("Rendszerbetű visszaállítása (Segoe UI)".into(), s)
    } else {
        let name = FONTS[sel];
        for (face, _) in FACES {
            s.push_str(&format!("Set-ItemProperty {fk} {} '';", psq(face)));
        }
        s.push_str(&format!("Set-ItemProperty {sk} 'Segoe UI' {}", psq(name)));
        (format!("Rendszerbetű: {name}"), s)
    }
}
