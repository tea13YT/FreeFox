//! Kétállású beállítások (ON/OFF kapcsolók) leírása, lekérdezése és alkalmazása.
//!
//! A legtöbb kapcsoló dokumentált rendszerleíró-adatbázis érték; kikapcsoláskor
//! az érték törlődik (vagy visszaáll), így a Windows alapállapota visszaállítható.

use std::sync::Mutex;

use crate::exec::{self, Action, psq};

#[derive(Clone, Copy)]
pub enum V {
    D(u32),
    S(&'static str),
    /// Bináris érték hexában, pl. `"00000000"`.
    B(&'static str),
}

/// Egy rendszerleíró érték: bekapcsolt érték és kikapcsolt érték (`None` = törlés).
pub struct Rv {
    pub key: &'static str,
    pub name: &'static str,
    pub on: V,
    pub off: Option<V>,
}

const fn rv(key: &'static str, name: &'static str, on: V, off: Option<V>) -> Rv {
    Rv { key, name, on, off }
}

pub enum Kind {
    /// Rendszerleíró értékek; az állapotot az első érték adja.
    Reg(&'static [Rv]),
    /// Bekapcsolva, ha a kulcs NEM létezik (pl. „3D objektumok” eltüntetése).
    KeyAbsent(&'static str),
    /// Bekapcsolva, ha a kulcs létezik; bekapcsoláskor ezek az értékek jönnek létre
    /// (alkulcs, név – üres = alapértelmezett, érték). `{EXE}` = a 2HB FoxComm útvonala.
    KeyPresent(&'static str, &'static [(&'static str, &'static str, V)]),
    /// PowerShell: a `check` `True`/`False` szöveget ír ki.
    Ps { check: &'static str, on: &'static str, off: &'static str },
    /// Reklámszűrő blokk a hosts fájlban.
    Hosts,
    /// Hangvezérlő elfogás: folyamatos, hallhatatlan jel az erősítő ébren tartására.
    Amp,
}

pub struct Tweak {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: Kind,
}

const fn t(id: &'static str, label: &'static str, kind: Kind) -> Tweak {
    Tweak { id, label, kind }
}

const CDM: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager";
const ADV: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced";

pub static TWEAKS: &[Tweak] = &[
    // ---------------------------------------------------------------- reklámvédelem
    t("ads_explorer", "A File Explorer hirdetések letiltása", Kind::Reg(&[rv(ADV, "ShowSyncProviderNotifications", V::D(0), None)])),
    t(
        "ads_settings",
        "Tiltsa le a Beállítások hirdetéseket",
        Kind::Reg(&[
            rv(CDM, "SubscribedContent-338393Enabled", V::D(0), None),
            rv(CDM, "SubscribedContent-353694Enabled", V::D(0), None),
            rv(CDM, "SubscribedContent-353696Enabled", V::D(0), None),
        ]),
    ),
    t(
        "ads_tailored",
        "A „Testreszabott élmények\" letiltása",
        Kind::Reg(&[rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", V::D(0), None)]),
    ),
    t(
        "ads_start",
        "A Start menü hirdetéseinek letiltása",
        Kind::Reg(&[
            rv(CDM, "SystemPaneSuggestionsEnabled", V::D(0), None),
            rv(CDM, "SubscribedContent-338388Enabled", V::D(0), None),
            rv(ADV, "Start_IrisRecommendations", V::D(0), None),
        ]),
    ),
    t(
        "ads_notif",
        "Értesítési javaslatok letiltása",
        Kind::Reg(&[rv(
            "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings\\Windows.SystemToast.Suggested",
            "Enabled",
            V::D(0),
            None,
        )]),
    ),
    t(
        "ads_bing",
        "Tiltsa le a Bing keresést helyi kereséskor",
        Kind::Reg(&[
            rv("HKCU\\Software\\Policies\\Microsoft\\Windows\\Explorer", "DisableSearchBoxSuggestions", V::D(1), None),
            rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search", "BingSearchEnabled", V::D(0), None),
        ]),
    ),
    t("ads_welcome", "Kapcsolja ki az „Üdvözöljük\" hirdetéseket", Kind::Reg(&[rv(CDM, "SubscribedContent-310093Enabled", V::D(0), None)])),
    t(
        "ads_tips",
        "Általános tippek és hirdetések letiltása",
        Kind::Reg(&[rv(CDM, "SubscribedContent-338389Enabled", V::D(0), None), rv(CDM, "SoftLandingEnabled", V::D(0), None)]),
    ),
    t(
        "ads_finish",
        "A \"Beállítás befejezése\" hirdetések letiltása",
        Kind::Reg(&[rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\UserProfileEngagement", "ScoobeSystemSettingEnabled", V::D(0), None)]),
    ),
    t(
        "ads_lock",
        "Tiltsa le a zárolási képernyőre vonatkozó\ntippeket és hirdetéseket",
        Kind::Reg(&[rv(CDM, "RotatingLockScreenOverlayEnabled", V::D(0), None), rv(CDM, "SubscribedContent-338387Enabled", V::D(0), None)]),
    ),
    t("ads_hosts", "Reklámok szűrése HOST lista", Kind::Hosts),
    t(
        "ads_personal",
        "A személyre szabott hirdetések letiltása",
        Kind::Reg(&[rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "Enabled", V::D(0), None)]),
    ),
    // ---------------------------------------------------------------- téma és felület
    t(
        "th_dark",
        "Sötét téma",
        Kind::Reg(&[
            rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme", V::D(0), Some(V::D(1))),
            rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "SystemUsesLightTheme", V::D(0), Some(V::D(1))),
        ]),
    ),
    t(
        "th_aero",
        "Aero-Mod",
        Kind::Reg(&[rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "EnableTransparency", V::D(1), Some(V::D(0)))]),
    ),
    t(
        "jcm_cmd",
        "CMD nyitás *JCM",
        Kind::KeyPresent(
            "HKCU\\Software\\Classes\\Directory\\Background\\shell\\OpenElevatedCmd",
            &[("", "", V::S("Parancssor megnyitása itt")), ("", "Icon", V::S("cmd.exe")), ("command", "", V::S("cmd.exe /s /k pushd \"%V\""))],
        ),
    ),
    t(
        "jcm_net",
        "Hálózati kapcs. *JCM",
        Kind::KeyPresent(
            "HKCU\\Software\\Classes\\Directory\\Background\\shell\\NCPA",
            &[("", "", V::S("Hálózati kapcsolatok")), ("", "Icon", V::S("netshell.dll")), ("command", "", V::S("control.exe ncpa.cpl"))],
        ),
    ),
    t(
        "jcm_apps",
        "App mappa nyitása *JCM",
        Kind::KeyPresent(
            "HKCU\\Software\\Classes\\Directory\\Background\\shell\\Appmappa",
            &[("", "", V::S("Alkalmazások mappa")), ("", "Icon", V::S("imageres.dll,-1023")), ("command", "", V::S("explorer.exe shell:AppsFolder"))],
        ),
    ),
    t(
        "jcm_fox",
        "Fox indítása *JCM",
        Kind::KeyPresent(
            "HKCU\\Software\\Classes\\Directory\\Background\\shell\\FoxStart",
            &[("", "", V::S("2HB FoxComm indítása")), ("", "Icon", V::S("\"{EXE}\"")), ("command", "", V::S("\"{EXE}\""))],
        ),
    ),
    t(
        "jcm_vol",
        "Hang vezérlője *JCM",
        Kind::KeyPresent(
            "HKCU\\Software\\Classes\\Directory\\Background\\shell\\MMSYS",
            &[("", "", V::S("Hangerő-keverő")), ("", "Icon", V::S("sndvol.exe")), ("command", "", V::S("sndvol.exe"))],
        ),
    ),
    t("th_seconds", "Óra másodpercek", Kind::Reg(&[rv(ADV, "ShowSecondsInSystemClock", V::D(1), None)])),
    t(
        "th_locksounds",
        "zárolási hangok bekapcsolása",
        Kind::Reg(&[
            rv("HKCU\\AppEvents\\EventLabels\\WindowsLogon", "ExcludeFromCPL", V::D(0), Some(V::D(1))),
            rv("HKCU\\AppEvents\\EventLabels\\WindowsLogoff", "ExcludeFromCPL", V::D(0), Some(V::D(1))),
            rv("HKCU\\AppEvents\\EventLabels\\WindowsUnlock", "ExcludeFromCPL", V::D(0), Some(V::D(1))),
        ]),
    ),
    t(
        "th_lockwall",
        "Háttérkép a zárképernyőn",
        Kind::Ps {
            check: "[bool]((Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\PersonalizationCSP' -ErrorAction SilentlyContinue).LockScreenImageStatus -eq 1)",
            on: "$w=(Get-ItemProperty 'HKCU:\\Control Panel\\Desktop').WallPaper; $p='HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\PersonalizationCSP'; if(!(Test-Path $p)){New-Item $p -Force|Out-Null}; Set-ItemProperty $p LockScreenImagePath $w; Set-ItemProperty $p LockScreenImageUrl $w; Set-ItemProperty $p LockScreenImageStatus 1 -Type DWord",
            off: "Remove-Item 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\PersonalizationCSP' -Recurse -ErrorAction SilentlyContinue",
        },
    ),
    // ---------------------------------------------------------------- speciális beállítások
    t("sp_3d", "Sajátgép a \"3D objektumok\" mappa eltüntetése", Kind::KeyAbsent("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\MyComputer\\NameSpace\\{0DB7E03F-FC29-4DC6-9020-FF41B59E513A}")),
    t(
        "sp_msa",
        "Tiltsa le a Microsoft-fiókkal való bejelentkezést a Windowsba",
        Kind::Reg(&[rv("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System", "NoConnectedUser", V::D(3), None)]),
    ),
    t(
        "sp_bootsnd",
        "Windows indítási hang letiltása",
        Kind::Reg(&[rv("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Authentication\\LogonUI\\BootAnimation", "DisableStartupSound", V::D(1), Some(V::D(0)))]),
    ),
    t(
        "sp_activity",
        "Windows tevékenység-előzmények letiltása",
        Kind::Reg(&[
            rv("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "EnableActivityFeed", V::D(0), None),
            rv("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "PublishUserActivities", V::D(0), None),
            rv("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "UploadUserActivities", V::D(0), None),
        ]),
    ),
    t(
        "sp_mrt",
        "Tiltsa le a \"Malware Removal Tool\" adatjelentését",
        Kind::Reg(&[rv("HKLM\\SOFTWARE\\Policies\\Microsoft\\MRT", "DontReportInfectionInformation", V::D(1), None)]),
    ),
    t("sp_bgapps", "\"Windows alkalmazások telepítése a háttérben\" tiltása", Kind::Reg(&[rv(CDM, "SilentInstalledAppsEnabled", V::D(0), None)])),
    t("sp_snap", "\"Auto-ablakméretezés húzással\"  letiltása", Kind::Reg(&[rv("HKCU\\Control Panel\\Desktop", "WindowArrangementActive", V::S("0"), Some(V::S("1")))])),
    t(
        "sp_shortcut",
        "Asztal: \"Parancsikonja\" szöveg tiltása",
        Kind::Reg(&[
            rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer", "link", V::B("00000000"), None),
            rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\NamingTemplates", "ShortcutNameTemplate", V::S("%s.lnk"), None),
        ]),
    ),
    t(
        "sp_clip",
        "Vágólap előzmények jobb-klikk menübe",
        Kind::Reg(&[rv("HKCU\\Software\\Microsoft\\Clipboard", "EnableClipboardHistory", V::D(1), Some(V::D(0)))]),
    ),
    t(
        "sp_smb1",
        "SMB V1.0 / CIFS Támogatás régi smb szerverekhez",
        Kind::Ps {
            check: "[bool]((Get-WindowsOptionalFeature -Online -FeatureName SMB1Protocol).State -eq 'Enabled')",
            on: "Enable-WindowsOptionalFeature -Online -FeatureName SMB1Protocol -All -NoRestart | Out-Null",
            off: "Disable-WindowsOptionalFeature -Online -FeatureName SMB1Protocol -NoRestart | Out-Null",
        },
    ),
    t(
        "sp_npp",
        "Notepad ++ Terminál-mód bekapcsolása",
        Kind::Reg(&[rv(
            "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\notepad.exe",
            "Debugger",
            V::S("\"C:\\Program Files\\Notepad++\\notepad++.exe\" -notepadStyleCmdline -z"),
            None,
        )]),
    ),
    t("sp_ext", "Fájlkiterjesztések megjelenítése", Kind::Reg(&[rv(ADV, "HideFileExt", V::D(0), Some(V::D(1)))])),
    t("sp_hidden", "Rejtett fájlok és mappák megjelenítése", Kind::Reg(&[rv(ADV, "Hidden", V::D(1), Some(V::D(2)))])),
    t("amp", "Hangvezérlő elfogás", Kind::Amp),
    t(
        "media_ext",
        "Kiterjesztett médiatámogatás (AV1 / HEVC / HEIF / WebP)",
        Kind::Ps {
            check: "[bool](Get-AppxPackage Microsoft.AV1VideoExtension)",
            on: "foreach($id in '9MVZQVXJBQ9V','9N4WGH0Z6VHQ','9PMMSR1CGPWG','9PG2DK419DRG'){ winget install --id $id -s msstore --accept-package-agreements --accept-source-agreements --silent | Out-Null }",
            off: "foreach($n in 'Microsoft.AV1VideoExtension','Microsoft.HEVCVideoExtension','Microsoft.HEIFImageExtension','Microsoft.WebpImageExtension'){ Get-AppxPackage $n | Remove-AppxPackage }",
        },
    ),
    // ---------------------------------------------------------------- felügyeleti eszközök
    t(
        "wu_drivers",
        "Windows Update Driverek auto telepítése",
        // Bekapcsolva = a Windows Update telepítheti a drivereket (nincs kizárás).
        Kind::Ps {
            check: "-not [bool]((Get-ItemProperty 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate' -ErrorAction SilentlyContinue).ExcludeWUDriversInQualityUpdate -eq 1)",
            on: "Remove-ItemProperty 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate' -Name ExcludeWUDriversInQualityUpdate -ErrorAction SilentlyContinue",
            off: "$p='HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate'; if(!(Test-Path $p)){New-Item $p -Force|Out-Null}; Set-ItemProperty $p ExcludeWUDriversInQualityUpdate 1 -Type DWord",
        },
    ),
    t(
        "wu_feature",
        "Windows Főverzió Frissítésének Letiltása",
        Kind::Ps {
            check: "[bool]((Get-ItemProperty 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate' -ErrorAction SilentlyContinue).TargetReleaseVersion -eq 1)",
            on: "$cv=Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion'; $pv= if([int]$cv.CurrentBuild -ge 22000){'Windows 11'}else{'Windows 10'}; $p='HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate'; if(!(Test-Path $p)){New-Item $p -Force|Out-Null}; Set-ItemProperty $p TargetReleaseVersion 1 -Type DWord; Set-ItemProperty $p ProductVersion $pv; Set-ItemProperty $p TargetReleaseVersionInfo $cv.DisplayVersion",
            off: "$p='HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate'; foreach($n in 'TargetReleaseVersion','ProductVersion','TargetReleaseVersionInfo'){ Remove-ItemProperty $p -Name $n -ErrorAction SilentlyContinue }",
        },
    ),
    t(
        "bk_restore",
        "Windows Biztonsági mentés",
        Kind::Ps {
            check: "[bool]((Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\SystemRestore' -ErrorAction SilentlyContinue).RPSessionInterval -eq 1)",
            on: "Enable-ComputerRestore -Drive \"$env:SystemDrive\\\"",
            off: "Disable-ComputerRestore -Drive \"$env:SystemDrive\\\"",
        },
    ),
    t(
        "net_ping",
        "Gép pingelhetőség Engedélyezése",
        Kind::Ps {
            check: "[bool](Get-NetFirewallRule -Name '2HB-FoxComm-ICMPv4' -ErrorAction SilentlyContinue)",
            on: "New-NetFirewallRule -Name '2HB-FoxComm-ICMPv4' -DisplayName '2HB FoxComm – ping engedélyezése' -Protocol ICMPv4 -IcmpType 8 -Direction Inbound -Action Allow | Out-Null",
            off: "Remove-NetFirewallRule -Name '2HB-FoxComm-ICMPv4'",
        },
    ),
    // ---------------------------------------------------------------- biztonság (Cell menü)
    t(
        "sec_uac",
        "UAC és SmartScreen letiltása",
        Kind::Reg(&[
            rv("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System", "EnableLUA", V::D(0), Some(V::D(1))),
            rv("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "EnableSmartScreen", V::D(0), None),
        ]),
    ),
    t(
        "sec_pua",
        "Fox és Endencio önvédelme",
        Kind::Ps { check: "[bool]((Get-MpPreference).PUAProtection -eq 1)", on: "Set-MpPreference -PUAProtection Enabled", off: "Set-MpPreference -PUAProtection Disabled" },
    ),
    t("sec_drivers", "Minden driver telepítést felold.", Kind::KeyAbsent("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DeviceInstall\\Restrictions")),
    t(
        "sec_child",
        "Windows gyerekzár aktiválása",
        Kind::Reg(&[
            rv("HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge", "ForceBingSafeSearch", V::D(2), None),
            rv("HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge", "ForceYouTubeRestrict", V::D(2), None),
            rv("HKLM\\SOFTWARE\\Policies\\Google\\Chrome", "ForceGoogleSafeSearch", V::D(1), None),
            rv("HKLM\\SOFTWARE\\Policies\\Google\\Chrome", "ForceYouTubeRestrict", V::D(2), None),
        ]),
    ),
    t(
        "sec_filewarn",
        "Fájl figyelmeztetések tiltása",
        Kind::Reg(&[rv("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Attachments", "SaveZoneInformation", V::D(1), None)]),
    ),
    t(
        "sec_defnotif",
        "Defender figyelmeztetések tiltása",
        Kind::Reg(&[rv("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows Defender Security Center\\Notifications", "DisableNotifications", V::D(1), None)]),
    ),
    // ---------------------------------------------------------------- hálózat / tartomány
    t(
        "net_ipv6",
        "IPV6 tiltás",
        Kind::Ps {
            check: "-not [bool](Get-NetAdapterBinding -ComponentID ms_tcpip6 | Where-Object Enabled)",
            on: "Disable-NetAdapterBinding -Name '*' -ComponentID ms_tcpip6",
            off: "Enable-NetAdapterBinding -Name '*' -ComponentID ms_tcpip6",
        },
    ),
    t(
        "dom_srvlink",
        "Szervermodulok parancsikonja az asztalon",
        Kind::Ps {
            check: "Test-Path (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Szervermodulok.lnk')",
            on: "$s=(New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'Szervermodulok.lnk')); $s.TargetPath=\"$env:windir\\System32\\control.exe\"; $s.Arguments='admintools'; $s.IconLocation=\"$env:windir\\System32\\imageres.dll,-114\"; $s.Save()",
            off: "Remove-Item (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Szervermodulok.lnk') -ErrorAction SilentlyContinue",
        },
    ),
    t(
        "dom_router",
        "IP-Enable-Router funkció",
        Kind::Reg(&[rv("HKLM\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters", "IPEnableRouter", V::D(1), Some(V::D(0)))]),
    ),
    t(
        "dom_srvmgr",
        "Kiszolgálókezelő tiltása indításkor",
        Kind::Reg(&[rv("HKLM\\SOFTWARE\\Microsoft\\ServerManager", "DoNotOpenServerManagerAtLogon", V::D(1), None)]),
    ),
    // ---------------------------------------------------------------- FoxComm eszközök
    t(
        "tools_startup",
        "Fox Oldalsáv Bekapcsolása",
        Kind::Ps {
            check: "[bool](Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run' -Name 'FoxSidebar64' -ErrorAction SilentlyContinue)",
            on: "$p='C:\\Windows\\Branding\\Lunava\\etc\\sidebar\\sidebar64.exe'; Set-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run' FoxSidebar64 $p",
            off: "Remove-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run' -Name 'FoxSidebar64' -ErrorAction SilentlyContinue",
        },
    ),
    t(
        "tools_reader",
        "Magyar szövegfelolvasó modul",
        Kind::Ps {
            check: "[bool]((Get-WindowsCapability -Online -Name 'Language.TextToSpeech~~~hu-HU~0.0.1.0' -ErrorAction SilentlyContinue).State -eq 'Installed')",
            on: "Add-WindowsCapability -Online -Name 'Language.TextToSpeech~~~hu-HU~0.0.1.0' | Out-Null; 'Szövegfelolvasó aktiválva'",
            off: "Remove-WindowsCapability -Online -Name 'Language.TextToSpeech~~~hu-HU~0.0.1.0' | Out-Null; 'Szövegfelolvasó kikapcsolva!'",
        },
    ),
];

pub fn get(id: &str) -> &'static Tweak {
    TWEAKS.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("ismeretlen kapcsoló: {id}"))
}

// ---------------------------------------------------------------- rendszerleíró segédek

/// `HKCU\...` → `Registry::HKEY_CURRENT_USER\...` PowerShell útvonal, idézve.
fn reg_path(key: &str) -> String {
    let (hive, rest) = key.split_once('\\').unwrap_or((key, ""));
    let full = match hive {
        "HKCU" => "HKEY_CURRENT_USER",
        "HKLM" => "HKEY_LOCAL_MACHINE",
        "HKCR" => "HKEY_CLASSES_ROOT",
        "HKU" => "HKEY_USERS",
        other => other,
    };
    psq(&format!("Registry::{full}\\{rest}"))
}

fn exe_path() -> String {
    std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default()
}

fn ps_value(v: V) -> (String, &'static str) {
    match v {
        V::D(n) => (n.to_string(), "DWord"),
        V::S(s) => (psq(&s.replace("{EXE}", &exe_path())), "String"),
        V::B(h) => {
            let bytes: Vec<String> = (0..h.len()).step_by(2).map(|i| format!("0x{}", &h[i..i + 2])).collect();
            (format!("([byte[]]({}))", bytes.join(",")), "Binary")
        }
    }
}

/// Kulcs létrehozása, ha hiányzik. (A `New-Item -Force` meglévő kulcson törölné az értékeket!)
fn ensure_key(path: &str) -> String {
    format!("if(!(Test-Path -LiteralPath {path})){{New-Item -Path {path} -Force|Out-Null}};")
}

fn set_value(key: &str, name: &str, v: V) -> String {
    let p = reg_path(key);
    let (val, ty) = ps_value(v);
    if name.is_empty() {
        format!("{}Set-Item -LiteralPath {p} -Value {val};", ensure_key(&p))
    } else {
        format!("{}New-ItemProperty -LiteralPath {p} -Name {} -Value {val} -PropertyType {ty} -Force|Out-Null;", ensure_key(&p), psq(name))
    }
}

fn del_value(key: &str, name: &str) -> String {
    format!("Remove-ItemProperty -LiteralPath {} -Name {} -ErrorAction SilentlyContinue;", reg_path(key), psq(name))
}

fn v_text(v: V) -> String {
    match v {
        V::D(n) => n.to_string(),
        V::S(s) => s.replace("{EXE}", &exe_path()),
        V::B(h) => h.to_lowercase(),
    }
}

// ---------------------------------------------------------------- alkalmazás

/// A kapcsoló átállításához szükséges művelet.
pub fn apply(tw: &'static Tweak, on: bool) -> Result<String, String> {
    match &tw.kind {
        Kind::Reg(vals) => {
            let mut s = String::new();
            for v in vals.iter() {
                match (on, v.off) {
                    (true, _) => s.push_str(&set_value(v.key, v.name, v.on)),
                    (false, Some(off)) => s.push_str(&set_value(v.key, v.name, off)),
                    (false, None) => s.push_str(&del_value(v.key, v.name)),
                }
            }
            exec::run_action(&Action::ps(s))
        }
        Kind::KeyAbsent(key) => {
            let p = reg_path(key);
            let s = if on { format!("Remove-Item -LiteralPath {p} -Recurse -ErrorAction SilentlyContinue") } else { ensure_key(&p) };
            exec::run_action(&Action::ps(s))
        }
        Kind::KeyPresent(key, vals) => {
            let s = if on {
                vals.iter()
                    .map(|(sub, name, v)| {
                        let k = if sub.is_empty() { key.to_string() } else { format!("{key}\\{sub}") };
                        set_value(&k, name, *v)
                    })
                    .collect::<String>()
            } else {
                format!("Remove-Item -LiteralPath {} -Recurse -ErrorAction SilentlyContinue", reg_path(key))
            };
            exec::run_action(&Action::ps(s))
        }
        Kind::Ps { on: a, off: b, .. } => exec::run_action(&Action::ps(if on { *a } else { *b })),
        Kind::Hosts => hosts_apply(on),
        Kind::Amp => amp_apply(on),
    }
}

/// Az összes rendszerleíró alapú kapcsoló állapota egyetlen PowerShell hívással.
pub fn query_registry() -> Vec<(&'static str, Option<bool>)> {
    let mut script = String::from(
        "function g($p,$n){ try { $v=(Get-ItemProperty -LiteralPath $p -Name $n -ErrorAction Stop).$n; if($v -is [byte[]]){ ($v|ForEach-Object{$_.ToString('x2')}) -join '' } else { \"$v\" } } catch { '<none>' } };",
    );
    let mut ids = Vec::new();
    for tw in TWEAKS {
        let line = match &tw.kind {
            Kind::Reg(vals) => format!("'{}=' + (g {} {});", tw.id, reg_path(vals[0].key), psq(vals[0].name)),
            Kind::KeyAbsent(k) | Kind::KeyPresent(k, _) => format!("'{}=' + (Test-Path -LiteralPath {});", tw.id, reg_path(k)),
            _ => continue,
        };
        script.push_str(&line);
        ids.push(tw.id);
    }
    let Ok(out) = exec::ps_query(&script) else {
        return ids.into_iter().map(|id| (id, None)).collect();
    };
    let mut res = Vec::new();
    for line in out.lines() {
        let Some((id, val)) = line.trim().split_once('=') else { continue };
        let Some(tw) = TWEAKS.iter().find(|t| t.id == id) else { continue };
        let state = match &tw.kind {
            Kind::Reg(vals) => Some(val == v_text(vals[0].on)),
            Kind::KeyAbsent(_) => Some(val == "False"),
            Kind::KeyPresent(..) => Some(val == "True"),
            _ => None,
        };
        res.push((tw.id, state));
    }
    res
}

/// Egy nem rendszerleíró alapú kapcsoló állapota.
pub fn query_one(tw: &'static Tweak) -> Option<bool> {
    match &tw.kind {
        Kind::Ps { check, .. } => exec::ps_query(check).ok().map(|o| o.trim().eq_ignore_ascii_case("true")),
        Kind::Hosts => exec::NATIVE.then(|| std::fs::read_to_string(hosts_file()).map(|s| s.contains(HOSTS_BEGIN)).unwrap_or(false)),
        Kind::Amp => Some(AMP.lock().map(|g| g.is_some()).unwrap_or(false)),
        _ => None,
    }
}

// ---------------------------------------------------------------- hosts reklámszűrő

const HOSTS_BEGIN: &str = "# >>> 2HB FoxComm reklámszűrő";
const HOSTS_END: &str = "# <<< 2HB FoxComm reklámszűrő";

/// A beépített reklám-domain lista (az eredeti rendszer hosts listája).
const AD_HOSTS_TXT: &str = include_str!("../assets/hosts_block.txt");

fn hosts_file() -> std::path::PathBuf {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    std::path::Path::new(&root).join("System32").join("drivers").join("etc").join("hosts")
}

/// A 2HB FoxComm blokk eltávolítása egy hosts tartalomból.
pub fn hosts_strip(content: &str) -> String {
    let mut out = Vec::new();
    let mut inside = false;
    for line in content.lines() {
        if line.trim() == HOSTS_BEGIN {
            inside = true;
            continue;
        }
        if line.trim() == HOSTS_END {
            inside = false;
            continue;
        }
        if !inside {
            out.push(line);
        }
    }
    let mut s = out.join("\r\n");
    s.push_str("\r\n");
    s
}

pub fn hosts_block() -> String {
    let mut s = format!("{HOSTS_BEGIN}\r\n");
    for h in AD_HOSTS_TXT.lines() {
        let h = h.trim();
        if !h.is_empty() {
            s.push_str(&format!("0.0.0.0 {h}\r\n"));
        }
    }
    s.push_str(HOSTS_END);
    s.push_str("\r\n");
    s
}

fn hosts_apply(on: bool) -> Result<String, String> {
    if !exec::NATIVE {
        return exec::run_action(&Action::exe("hosts", &[if on { "+2HB-FoxComm" } else { "-2HB-FoxComm" }]));
    }
    let path = hosts_file();
    let old = std::fs::read_to_string(&path).map_err(|e| format!("hosts: {e}"))?;
    let mut new = hosts_strip(&old);
    if on {
        new.push_str(&hosts_block());
    }
    std::fs::write(&path, new).map_err(|e| format!("hosts írás (rendszergazda kell): {e}"))?;
    let _ = exec::run_action(&Action::exe("ipconfig", &["/flushdns"]));
    Ok(format!("{} tartomány {}", AD_HOSTS_TXT.lines().count(), if on { "blokkolva" } else { "feloldva" }))
}

// ---------------------------------------------------------------- hangvezérlő elfogás

static AMP: Mutex<Option<std::process::Child>> = Mutex::new(None);

/// 1 másodperces, 16 bites mono WAV ±1 amplitúdójú zajjal (hallhatatlan,
/// de nem digitális csend, így az erősítő/hangkártya nem kapcsol le).
pub fn keepalive_wav() -> Vec<u8> {
    let rate = 44_100u32;
    let n = rate;
    let data_len = n * 2;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    let mut s = 0x1234_5678u32;
    for _ in 0..n {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let sample: i16 = (s % 3) as i16 - 1;
        v.extend_from_slice(&sample.to_le_bytes());
    }
    v
}

fn amp_apply(on: bool) -> Result<String, String> {
    let mut guard = AMP.lock().map_err(|_| "zárolási hiba".to_string())?;
    if let Some(mut child) = guard.take() {
        let _ = child.kill();
    }
    if !on {
        return Ok("Hangvezérlő elfogás kikapcsolva".into());
    }
    if !exec::NATIVE {
        return exec::run_action(&Action::exe("keepalive", &["44.1kHz"]));
    }
    let wav = std::env::temp_dir().join("freefox-keepalive.wav");
    std::fs::write(&wav, keepalive_wav()).map_err(|e| e.to_string())?;
    let script = format!("$p=New-Object Media.SoundPlayer {}; $p.PlayLooping(); while($true){{ Start-Sleep -Seconds 3600 }}", psq(&wav.display().to_string()));
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-EncodedCommand", &exec::ps_encode(&script)]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let child = cmd.spawn().map_err(|e| e.to_string())?;
    *guard = Some(child);
    Ok("Hangvezérlő elfogás aktív".into())
}

/// Kilépéskor a háttér-lejátszó leállítása.
pub fn shutdown() {
    if let Ok(mut g) = AMP.lock()
        && let Some(mut c) = g.take()
    {
        let _ = c.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique() {
        let mut ids: Vec<_> = TWEAKS.iter().map(|t| t.id).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len());
    }

    #[test]
    fn hosts_roundtrip_is_idempotent() {
        let base = "127.0.0.1 localhost\r\n";
        let with = format!("{}{}", hosts_strip(base), hosts_block());
        assert!(with.contains("0.0.0.0 doubleclick.net"));
        let twice = format!("{}{}", hosts_strip(&with), hosts_block());
        assert_eq!(with, twice);
        assert_eq!(hosts_strip(&with), hosts_strip(base));
        assert!(!hosts_strip(&with).contains("doubleclick"));
    }

    #[test]
    fn reg_paths_expand_hives() {
        assert_eq!(reg_path("HKCU\\Software\\X"), "'Registry::HKEY_CURRENT_USER\\Software\\X'");
        assert_eq!(reg_path("HKLM\\A"), "'Registry::HKEY_LOCAL_MACHINE\\A'");
    }

    #[test]
    fn binary_value_formats() {
        assert_eq!(ps_value(V::B("00ff")).0, "([byte[]](0x00,0xff))");
        assert_eq!(v_text(V::B("00FF")), "00ff");
    }

    #[test]
    fn keepalive_wav_is_valid() {
        let w = keepalive_wav();
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(w.len(), 44 + 44_100 * 2);
        let samples = w[44..].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]]));
        assert!(samples.clone().all(|s| (-1..=1).contains(&s)));
        assert!(samples.clone().any(|s| s != 0));
    }
}
