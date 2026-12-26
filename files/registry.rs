//! Windows registry read helpers for Restream Studio Pro.

pub const APP_KEY: &str = "Software\\Restream\\Restream Studio Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Restream Studio Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Restream Studio Pro") },
        RegValue { name: "Version",     value: String::from("v3.3.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Restream Studio Pro") },
        RegValue { name: "Publisher",       value: String::from("Restream") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Restream Studio Pro\\uninstall.exe\"") },
    ]
}
