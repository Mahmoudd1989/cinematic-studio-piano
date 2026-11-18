//! Windows registry read helpers for Cinematic Studio Piano.

pub const APP_KEY: &str = "Software\\Cinematic\\Cinematic Studio Piano";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cinematic Studio Piano";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cinematic Studio Piano") },
        RegValue { name: "Version",     value: String::from("v3.6.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cinematic Studio Piano") },
        RegValue { name: "Publisher",       value: String::from("Cinematic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cinematic Studio Piano\\uninstall.exe\"") },
    ]
}
