//! Rendszerinformációk: CPU, RAM, OS, hálózati forgalom.

use std::time::Instant;

use sysinfo::{Networks, System};

pub struct NetIf {
    pub name: String,
    pub rx_rate: f64,
    pub tx_rate: f64,
    pub rx_total: u64,
    pub tx_total: u64,
    pub ipv4: Option<(String, u8)>,
}

pub struct SysInfo {
    sys: Option<System>,
    nets: Option<Networks>,
    last: Instant,
    pub cpu_name: String,
    /// pl. „Windows 11 Pro”
    pub os_long: String,
    /// .NET-féle platformnév: Win32NT / Unix
    pub platform: &'static str,
    /// pl. „10.0.26100.2605” – Windows alatt később pontosítja a háttér-lekérdezés.
    pub os_build: String,
    /// pl. „24H2”
    pub edition: String,
    pub kernel: String,
    pub host: String,
    pub ram_pct: f32,
    pub cpu_pct: f32,
    pub ifs: Vec<NetIf>,
}

impl SysInfo {
    pub fn new() -> Self {
        let mut sys = System::new().ok();
        if let Some(s) = sys.as_mut() {
            s.refresh_memory();
            s.refresh_cpu_all();
        }
        let cpu_name = sys
            .as_ref()
            .and_then(|s| s.cpus().first().map(|c| c.brand().trim().to_owned()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Ismeretlen processzor".into());
        let os_long = System::long_os_version().unwrap_or_else(|_| std::env::consts::OS.into());
        let kernel = System::kernel_version().unwrap_or_default();
        let os_build = if cfg!(windows) { System::os_version().unwrap_or_default() } else { kernel.clone() };
        let edition = if cfg!(windows) { String::new() } else { System::os_version().unwrap_or_default() };
        let mut me = Self {
            sys,
            nets: Networks::new_with_refreshed_list().ok(),
            last: Instant::now(),
            cpu_name,
            os_long,
            platform: if cfg!(windows) { "Win32NT" } else { "Unix" },
            os_build,
            edition,
            kernel,
            host: System::host_name().unwrap_or_default(),
            ram_pct: 0.0,
            cpu_pct: 0.0,
            ifs: Vec::new(),
        };
        me.sample(1.0);
        me
    }

    /// Másodpercenkénti frissítés.
    pub fn tick(&mut self) {
        let dt = self.last.elapsed().as_secs_f64();
        if dt >= 1.0 {
            self.last = Instant::now();
            self.sample(dt);
        }
    }

    fn sample(&mut self, dt: f64) {
        if let Some(s) = self.sys.as_mut() {
            s.refresh_memory();
            s.refresh_cpu_usage();
            let total = s.total_memory().max(1) as f32;
            self.ram_pct = s.used_memory() as f32 / total * 100.0;
            self.cpu_pct = s.global_cpu_usage();
        }
        if let Some(n) = self.nets.as_mut() {
            n.refresh(true);
            let mut ifs: Vec<NetIf> = n
                .iter()
                .map(|(name, d)| NetIf {
                    name: name.to_string_lossy().into_owned(),
                    rx_rate: d.received() as f64 / dt,
                    tx_rate: d.transmitted() as f64 / dt,
                    rx_total: d.total_received(),
                    tx_total: d.total_transmitted(),
                    ipv4: d.ip_networks().iter().find(|ip| ip.addr.is_ipv4()).map(|ip| (ip.addr.to_string(), ip.prefix)),
                })
                .filter(|i| i.name != "lo")
                .collect();
            ifs.sort_by(|a, b| b.ipv4.is_some().cmp(&a.ipv4.is_some()).then(b.rx_total.cmp(&a.rx_total)));
            self.ifs = ifs;
        }
    }

    /// Az első IPv4-címmel rendelkező csatoló.
    pub fn primary_ipv4(&self) -> Option<(String, u8)> {
        self.ifs.iter().find_map(|i| i.ipv4.clone())
    }
}

/// Bájt/s → olvasható sebesség.
pub fn rate(bps: f64) -> String {
    let kb = bps / 1024.0;
    if kb < 1024.0 { format!("{kb:.1} KB/s") } else { format!("{:.2} MB/s", kb / 1024.0) }
}

/// Bájt → olvasható mennyiség.
pub fn amount(b: u64) -> String {
    let b = b as f64;
    let mb = b / 1024.0 / 1024.0;
    if mb < 1024.0 { format!("{mb:.1} MB") } else { format!("{:.2} GB", mb / 1024.0) }
}

/// CIDR prefix → pontozott maszk.
pub fn mask(prefix: u8) -> String {
    let m: u32 = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix.min(32)) };
    format!("{}.{}.{}.{}", m >> 24, (m >> 16) & 255, (m >> 8) & 255, m & 255)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_from_prefix() {
        assert_eq!(mask(24), "255.255.255.0");
        assert_eq!(mask(16), "255.255.0.0");
        assert_eq!(mask(0), "0.0.0.0");
        assert_eq!(mask(32), "255.255.255.255");
    }

    #[test]
    fn human_units() {
        assert_eq!(rate(2048.0), "2.0 KB/s");
        assert_eq!(amount(3 * 1024 * 1024 * 1024), "3.00 GB");
    }
}
