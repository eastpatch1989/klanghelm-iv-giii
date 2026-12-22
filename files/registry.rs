//! Windows registry read helpers for Klanghelm Iv Giii.

pub const APP_KEY: &str = "Software\\Klanghelm\\Klanghelm Iv Giii";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Klanghelm Iv Giii";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Klanghelm Iv Giii") },
        RegValue { name: "Version",     value: String::from("v4.8.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Klanghelm Iv Giii") },
        RegValue { name: "Publisher",       value: String::from("Klanghelm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Klanghelm Iv Giii\\uninstall.exe\"") },
    ]
}
