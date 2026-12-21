//! Telepítő központ: három csoport, winget-alapú telepítés.
//! Ha egy programnak nincs winget csomagja, a hivatalos letöltőoldal nyílik meg.

use egui::{Align2, Ui};

use crate::app::{self, App};
use crate::exec::Action;
use crate::kit::{self, Fam, hex, r};

#[derive(Default)]
pub struct State {
    pub silent: bool,
}

/// (felirat, winget azonosító, tartalék letöltőoldal)
type Pkg = (&'static str, Option<&'static str>, &'static str);

const G1: [[Pkg; 4]; 4] = [
    [
        ("KM Player", None, "https://www.kmplayer.com/home"),
        ("Winamp 2012", Some("Winamp.Winamp"), "https://www.winamp.com/"),
        ("Avidemux", Some("Avidemux.Avidemux"), "https://avidemux.sourceforge.net/"),
        ("mp3-wav konv.", None, "https://www.freac.org/"),
    ],
    [
        ("OBS Studio", Some("OBSProject.OBSStudio"), "https://obsproject.com/"),
        ("KDN Live v. Editor", Some("KDE.Kdenlive"), "https://kdenlive.org/"),
        ("Paint.NET Kép Editor", Some("dotPDN.PaintDotNet"), "https://www.getpaint.net/"),
        ("Furmark Tester", Some("Geeks3D.FurMark.2"), "https://geeks3d.com/furmark/"),
    ],
    [
        ("Office 365", Some("Microsoft.Office"), "https://www.office.com/"),
        ("LibreOffice", Some("TheDocumentFoundation.LibreOffice"), "https://www.libreoffice.org/"),
        ("Thunderbird", Some("Mozilla.Thunderbird"), "https://www.thunderbird.net/"),
        ("Postman", Some("Postman.Postman"), "https://www.postman.com/downloads/"),
    ],
    [
        ("Rustdesk", None, "https://rustdesk.com/"),
        ("Anydesk", Some("AnyDesk.AnyDesk"), "https://anydesk.com/"),
        ("Telegram Call", Some("Telegram.TelegramDesktop"), "https://desktop.telegram.org/"),
        ("Element Call", Some("Element.Element"), "https://element.io/download"),
    ],
];

const G2: [[Pkg; 4]; 4] = [
    [
        ("Heidi SQL kliens", Some("HeidiSQL.HeidiSQL"), "https://www.heidisql.com/"),
        ("Bitwarden", Some("Bitwarden.Bitwarden"), "https://bitwarden.com/download/"),
        ("Bitwise SSH", Some("Bitvise.SSH.Client"), "https://www.bitvise.com/ssh-client"),
        ("MS. DirectX telepítő", Some("Microsoft.DirectX"), "https://www.microsoft.com/download/details.aspx?id=35"),
    ],
    [
        ("Unlocker filetörlő", Some("IObit.IObitUnlocker"), "https://www.iobit.com/en/iobit-unlocker.php"),
        ("iPhone 3uTools", None, "https://www.3u.com/"),
        ("Niubi Partitioner", Some("NIUBI.PartitionEditor"), "https://www.hdd-tool.com/"),
        ("DiskCopy Tool", None, "https://www.easeus.com/disk-copy/"),
    ],
    [
        ("Visual Studio telepítő", Some("Microsoft.VisualStudio.2022.Community"), "https://visualstudio.microsoft.com/"),
        ("KillDisk Eraser", None, "https://www.killdisk.com/"),
        ("DDU Uninstaller", Some("Wagnardsoft.DisplayDriverUninstaller"), "https://www.wagnardsoft.com/"),
        ("Távoli asztal kliens", Some("Microsoft.RemoteDesktopClient"), "https://learn.microsoft.com/windows-server/remote/remote-desktop-services/clients/windowsdesktop"),
    ],
    [
        (".NET 6.0 Telepítő", Some("Microsoft.DotNet.DesktopRuntime.6"), "https://dotnet.microsoft.com/download/dotnet/6.0"),
        (".NET 7.0 Telepítő", Some("Microsoft.DotNet.DesktopRuntime.7"), "https://dotnet.microsoft.com/download/dotnet/7.0"),
        (".NET 8.0 Telepítő", Some("Microsoft.DotNet.DesktopRuntime.8"), "https://dotnet.microsoft.com/download/dotnet/8.0"),
        (".NET 9.0 Telepítő", Some("Microsoft.DotNet.DesktopRuntime.9"), "https://dotnet.microsoft.com/download/dotnet/9.0"),
    ],
];

/// Telepítés látható konzolban (követhető a folyamat), csendes vagy interaktív módban.
pub fn winget_action(id: &str, name: &str, silent: bool) -> Action {
    let mode = if silent { "--silent" } else { "--interactive" };
    Action::console(format!(
        "title {name} telepítése & winget install -e --id {id} {mode} --accept-package-agreements --accept-source-agreements"
    ))
}

fn install(app: &mut App, pkg: &Pkg) {
    let (label, id, url) = *pkg;
    match id {
        Some(id) => {
            let a = winget_action(id, label, app.st.install.silent);
            app.run(format!("{label} telepítése elindítva"), vec![a]);
        }
        None => app.run(format!("{label} letöltőoldala"), vec![Action::open(url)]),
    }
}

fn group(app: &mut App, ui: &mut Ui, rows: &[[Pkg; 4]; 4], y0: f32) {
    let cols = [(107.0, 256.0), (285.0, 432.0), (561.0, 709.0), (752.0, 900.0)];
    for (ci, col) in rows.iter().enumerate() {
        for (ri, pkg) in col.iter().enumerate() {
            let y = y0 + ri as f32 * 38.3;
            let (x0, x1) = cols[ci];
            let mut st = kit::ORANGE_BTN;
            if pkg.0.len() > 17 {
                st.size = 13.5;
            }
            let resp = kit::button(ui, r(x0, y, x1, y + 26.0), pkg.0, &st);
            let resp = match pkg.1 {
                Some(id) => resp.on_hover_text(format!("winget: {id}")),
                None => resp.on_hover_text(format!("Letöltőoldal: {}", pkg.2)),
            };
            if resp.clicked() {
                install(app, pkg);
            }
        }
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    app::header(app, ui, 87.0);
    for (y0, y1) in [(142.0, 312.0), (352.0, 522.0), (563.0, 682.0)] {
        kit::panel(ui, r(58.0, y0, 945.0, y1), hex(0x3a2ae0), hex(0x5ac81a), kit::Dir::Down);
    }
    app.assets.image_stretch(ui, "u2015__WinactImage.Image", r(462.0, 181.0, 553.0, 279.0));
    app.assets.image_stretch(ui, "u2015__PictureBox3.Image", r(469.0, 391.0, 548.0, 491.0));
    app.assets.image_stretch(ui, "u2015__PictureBox4.Image", r(461.0, 584.0, 551.0, 671.0));

    group(app, ui, &G1, 158.0);
    group(app, ui, &G2, 368.0);

    let g3: [(f32, f32, Pkg); 5] = [
        (107.0, 590.0, ("2HB Videó letöltő", Some("yt-dlp.yt-dlp"), "https://github.com/yt-dlp/yt-dlp")),
        (107.0, 628.0, ("2H BassPlayer", Some("AIMP.AIMP"), "https://www.aimp.ru/")),
        (292.0, 590.0, ("Java SE", Some("Oracle.JavaRuntimeEnvironment"), "https://www.java.com/download/")),
        (292.0, 628.0, ("SQL MM-Studio", Some("Microsoft.SQLServerManagementStudio"), "https://aka.ms/ssmsfullsetup")),
        (668.0, 609.0, ("Arduino IDE", Some("ArduinoSA.IDE.stable"), "https://www.arduino.cc/en/software")),
    ];
    for (x, y, pkg) in g3.iter() {
        let mut st = kit::CYAN_BTN;
        if pkg.0.len() > 16 {
            st.size = 13.0;
        }
        if kit::button(ui, r(*x, *y, x + 148.0, y + 25.0), pkg.0, &st).clicked() {
            install(app, pkg);
        }
    }

    let silent = app.st.install.silent;
    if kit::toggle(ui, &app.assets, r(58.0, 693.0, 122.0, 721.0), Some(silent), false).clicked() {
        app.st.install.silent = !silent;
    }
    kit::text(ui, kit::p(135.0, 708.0), Align2::LEFT_CENTER, "Néma telepítés használata, ahol az lehetséges", 14.0, Fam::Regular, hex(0xe8e01a));
}
