//! Windows registry read helpers for Langsmith.

pub const APP_KEY: &str = "Software\\Langsmith\\Langsmith";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Langsmith";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Langsmith") },
        RegValue { name: "Version",     value: String::from("v2.6.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Langsmith") },
        RegValue { name: "Publisher",       value: String::from("Langsmith") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Langsmith\\uninstall.exe\"") },
    ]
}
