//! Az egyes oldalak. Minden oldal abszolút koordinátákkal rajzol, a minta szerint.

pub mod about;
pub mod admin;
pub mod ads;
pub mod apps;
pub mod domain;
pub mod drivers;
pub mod home;
pub mod install;
pub mod network;
pub mod security;
pub mod special;
pub mod theme;
pub mod tools;

use crate::app::{App, Page};

#[derive(Default)]
pub struct State {
    pub install: install::State,
    pub theme: theme::State,
    pub admin: admin::State,
    pub security: security::State,
    pub apps: apps::State,
    pub network: network::State,
    pub domain: domain::State,
    pub drivers: drivers::State,
    pub about: about::State,
    pub tools: tools::State,
}

/// Első belépéskor betöltendő adatok.
pub fn on_first_enter(app: &mut App, page: Page) {
    match page {
        Page::Theme => theme::load(app),
        Page::Admin => admin::load(app),
        Page::Security => security::load(app),
        Page::Apps => apps::load(app),
        Page::Network => network::load(app),
        Page::Domain => domain::load(app),
        Page::Drivers => drivers::load(app),
        Page::Tools => tools::load(app),
        _ => {}
    }
}

/// Oldal-specifikus háttérfeladat eredménye.
pub fn on_result(app: &mut App, page: Page, what: &'static str, result: Result<String, String>) {
    match page {
        Page::Theme => theme::on_result(app, what, result),
        Page::Admin => admin::on_result(app, what, result),
        Page::Security => security::on_result(app, what, result),
        Page::Apps => apps::on_result(app, what, result),
        Page::Network => network::on_result(app, what, result),
        Page::Domain => domain::on_result(app, what, result),
        Page::Drivers => drivers::on_result(app, what, result),
        Page::Tools => tools::on_result(app, what, result),
        _ => {}
    }
}

/// Megerősítő párbeszéd utáni oldal-specifikus folytatás.
pub fn confirmed(app: &mut App, page: Page, what: &'static str) {
    if page == Page::Apps {
        apps::confirmed(app, what);
    }
}

/// Lebegő ablakok (kivételkezelő, driver export/import, WireGuard konfig).
pub fn windows(app: &mut App, ctx: &egui::Context) {
    security::exclusions_window(app, ctx);
    drivers::export_window(app, ctx);
    network::wg_window(app, ctx);
}

/// JSON tömb vagy egyetlen objektum → tömb (a PowerShell `ConvertTo-Json`
/// egyelemű eredménynél nem ad tömböt).
pub fn json_list(s: &str) -> Vec<serde_json::Value> {
    match serde_json::from_str::<serde_json::Value>(s.trim()) {
        Ok(serde_json::Value::Array(a)) => a,
        Ok(v @ serde_json::Value::Object(_)) => vec![v],
        _ => Vec::new(),
    }
}

pub fn jstr(v: &serde_json::Value, key: &str) -> String {
    match v.get(key) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_list_accepts_single_object() {
        assert_eq!(json_list(r#"{"a":1}"#).len(), 1);
        assert_eq!(json_list(r#"[{"a":1},{"a":2}]"#).len(), 2);
        assert!(json_list("").is_empty());
        assert_eq!(jstr(&json_list(r#"{"a":"x","b":true}"#)[0], "b"), "true");
    }
}
