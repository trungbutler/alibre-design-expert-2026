//! Windows registry read helpers for Alibre Design Expert 2026.

pub const APP_KEY: &str = "Software\\Alibre\\Alibre Design Expert 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alibre Design Expert 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Alibre Design Expert 2026") },
        RegValue { name: "Version",     value: String::from("v3.3.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Alibre Design Expert 2026") },
        RegValue { name: "Publisher",       value: String::from("Alibre") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Alibre Design Expert 2026\\uninstall.exe\"") },
    ]
}
