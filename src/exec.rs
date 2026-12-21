//! Parancsok futtatása háttérszálon.
//!
//! Windows alatt a műveletek `reg.exe`, PowerShell, `winget` és a beépített
//! vezérlőpult-hívások. Más rendszeren minden módosító művelet szimulált:
//! a felület kipróbálható, de semmi nem változik a gépen.

use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};

/// Igaz, ha a műveletek ténylegesen végrehajtódnak (Windows).
pub const NATIVE: bool = cfg!(windows);

#[derive(Clone, Debug)]
pub enum Action {
    /// PowerShell szkript (rejtett ablakban).
    Ps(String),
    /// Program argumentumokkal (rejtett ablakban).
    Exe(String, Vec<String>),
    /// Megnyitás a héjjal: URL, `ms-settings:`, mappa, `.msc`, `.cpl`.
    Open(String),
    /// Látható konzolablak, a parancs után nyitva marad.
    Console(String),
    /// Program indítása leválasztva (GUI).
    Spawn(String, Vec<String>),
}

impl Action {
    pub fn ps(s: impl Into<String>) -> Self {
        Self::Ps(s.into())
    }
    pub fn exe(p: &str, args: &[&str]) -> Self {
        Self::Exe(p.into(), args.iter().map(|s| s.to_string()).collect())
    }
    pub fn open(s: impl Into<String>) -> Self {
        Self::Open(s.into())
    }
    pub fn console(s: impl Into<String>) -> Self {
        Self::Console(s.into())
    }
    /// PowerShell szkript látható, nyitva maradó ablakban.
    pub fn ps_console(script: &str) -> Self {
        Self::Console(format!("powershell -NoProfile -NoExit -ExecutionPolicy Bypass -EncodedCommand {}", ps_encode(script)))
    }
    pub fn spawn(p: &str, args: &[&str]) -> Self {
        Self::Spawn(p.into(), args.iter().map(|s| s.to_string()).collect())
    }

    pub fn describe(&self) -> String {
        match self {
            Action::Ps(s) => format!("powershell: {}", s.lines().next().unwrap_or("")),
            Action::Exe(p, a) | Action::Spawn(p, a) => format!("{p} {}", a.join(" ")),
            Action::Open(s) => format!("megnyitás: {s}"),
            Action::Console(s) => format!("konzol: {s}"),
        }
    }
}

/// Egy befejezett háttérfeladat eredménye.
pub struct Done<T> {
    pub tag: T,
    pub result: Result<String, String>,
}

pub struct Runner<T> {
    tx: Sender<Done<T>>,
    rx: Receiver<Done<T>>,
    ctx: egui::Context,
}

impl<T: Send + 'static> Runner<T> {
    pub fn new(ctx: egui::Context) -> Self {
        let (tx, rx) = channel();
        Self { tx, rx, ctx }
    }

    /// Műveletek sorban, háttérszálon; az első hibánál megáll.
    pub fn run(&self, tag: T, actions: Vec<Action>) {
        self.job(tag, move || {
            let mut out = String::new();
            for a in actions {
                let o = run_action(&a)?;
                if !o.trim().is_empty() {
                    out.push_str(o.trim_end());
                    out.push('\n');
                }
            }
            Ok(out)
        });
    }

    /// Tetszőleges háttérmunka.
    pub fn job(&self, tag: T, f: impl FnOnce() -> Result<String, String> + Send + 'static) {
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let result = f();
            let _ = tx.send(Done { tag, result });
            ctx.request_repaint();
        });
    }

    pub fn poll(&self) -> Vec<Done<T>> {
        self.rx.try_iter().collect()
    }
}

#[cfg(windows)]
pub fn hidden(cmd: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW)
}

#[cfg(not(windows))]
pub fn hidden(cmd: &mut Command) -> &mut Command {
    cmd
}

/// Kimenet dekódolása: a konzolos Windows-eszközök OEM kódlapot használnak.
fn decode(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_owned(),
        Err(_) => bytes.iter().map(|&b| cp852(b)).collect(),
    }
}

/// CP852 (közép-európai OEM) → Unicode, a magyar ékezetekhez elég pontosan.
fn cp852(b: u8) -> char {
    match b {
        0x00..=0x7f => b as char,
        0x81 => 'ü',
        0x82 => 'é',
        0x84 => 'ä',
        0x8b => 'ő',
        0x8a => 'Ő',
        0x90 => 'É',
        0x94 => 'ö',
        0x99 => 'Ö',
        0x9a => 'Ü',
        0xa0 => 'á',
        0xa1 => 'í',
        0xa2 => 'ó',
        0xa3 => 'ú',
        0xb5 => 'Á',
        0xd6 => 'Í',
        0xe0 => 'Ó',
        0xe9 => 'Ú',
        0xfb => 'ű',
        0xeb => 'Ű',
        _ => '?',
    }
}

/// PowerShell -EncodedCommand: UTF-16LE + base64, így nincs idézőjel-gond.
pub fn ps_encode(script: &str) -> String {
    let full = format!("$ProgressPreference='SilentlyContinue';[Console]::OutputEncoding=[Text.Encoding]::UTF8;{script}");
    let bytes: Vec<u8> = full.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    base64(&bytes)
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

fn output(cmd: &mut Command) -> Result<String, String> {
    let out = hidden(cmd).stdin(Stdio::null()).output().map_err(|e| format!("nem indítható: {e}"))?;
    let stdout = decode(&out.stdout);
    if out.status.success() {
        Ok(stdout)
    } else {
        let err = decode(&out.stderr);
        let msg = if err.trim().is_empty() { stdout } else { err };
        Err(msg.trim().lines().take(4).collect::<Vec<_>>().join(" "))
    }
}

/// Egy művelet végrehajtása (vagy szimulációja nem Windows rendszeren).
pub fn run_action(a: &Action) -> Result<String, String> {
    if !NATIVE {
        return simulate(a);
    }
    match a {
        Action::Ps(script) => output(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &ps_encode(script)])),
        Action::Exe(p, args) => output(Command::new(p).args(args)),
        Action::Open(target) => shell_open(target),
        Action::Console(cmdline) => console(cmdline),
        Action::Spawn(p, args) => hidden(Command::new(p).args(args)).spawn().map(|_| String::new()).map_err(|e| format!("{p}: {e}")),
    }
}

#[cfg(windows)]
fn shell_open(target: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    // `start "" "<cél>"` – a raw_arg megőrzi a pontos idézést.
    hidden(Command::new("cmd").raw_arg(format!("/c start \"\" \"{target}\"")))
        .spawn()
        .map(|_| String::new())
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
fn console(cmdline: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    Command::new("cmd")
        .raw_arg(format!("/c start \"2HB FoxComm\" cmd /k \"{cmdline}\""))
        .spawn()
        .map(|_| String::new())
        .map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn shell_open(_: &str) -> Result<String, String> {
    unreachable!()
}

#[cfg(not(windows))]
fn console(_: &str) -> Result<String, String> {
    unreachable!()
}

fn simulate(a: &Action) -> Result<String, String> {
    // Webcímek Linuxon is megnyílnak, minden más csak naplózódik.
    if let Action::Open(t) = a
        && (t.starts_with("http://") || t.starts_with("https://"))
    {
        return Command::new("xdg-open").arg(t).spawn().map(|_| String::new()).map_err(|e| e.to_string());
    }
    std::thread::sleep(std::time::Duration::from_millis(250));
    Ok(format!("[szimuláció] {}", a.describe()))
}

/// Egyszerű, szinkron PowerShell-lekérdezés (háttérszálból hívandó).
pub fn ps_query(script: &str) -> Result<String, String> {
    if !NATIVE {
        return Err("csak Windows alatt".into());
    }
    run_action(&Action::ps(script))
}

/// Fut-e a program rendszergazdaként (Windows); máshol mindig igaz.
pub fn is_admin() -> bool {
    if !NATIVE {
        return true;
    }
    hidden(&mut Command::new("net")).arg("session").stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false)
}

/// Újraindítás emelt jogosultsággal (UAC prompt), majd kilépés.
pub fn relaunch_as_admin() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let script = format!("Start-Process -FilePath '{}' -Verb RunAs", exe.display().to_string().replace('\'', "''"));
    run_action(&Action::ps(script)).map(|_| ())
}

/// Szöveg biztonságos beágyazása egyszeres idézőjeles PowerShell-literálba.
pub fn psq(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_reference() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn psq_escapes_quotes() {
        assert_eq!(psq("a'b"), "'a''b'");
    }

    #[test]
    fn cp852_hungarian() {
        let s: String = [0xa0u8, 0x82, 0x8b, 0xfb].iter().map(|&b| cp852(b)).collect();
        assert_eq!(s, "áéőű");
    }
}
