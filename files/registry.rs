//! Windows registry read helpers for Eventide H9 Max Plugin Bundle.

pub const APP_KEY: &str = "Software\\Eventide\\Eventide H9 Max Plugin Bundle";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eventide H9 Max Plugin Bundle";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eventide H9 Max Plugin Bundle") },
        RegValue { name: "Version",     value: String::from("v2.1.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eventide H9 Max Plugin Bundle") },
        RegValue { name: "Publisher",       value: String::from("Eventide") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eventide H9 Max Plugin Bundle\\uninstall.exe\"") },
    ]
}
