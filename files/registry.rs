//! Windows registry read helpers for Screenhunter Pro 7.

pub const APP_KEY: &str = "Software\\Screenhunter\\Screenhunter Pro 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Screenhunter Pro 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Screenhunter Pro 7") },
        RegValue { name: "Version",     value: String::from("v1.4.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Screenhunter Pro 7") },
        RegValue { name: "Publisher",       value: String::from("Screenhunter") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Screenhunter Pro 7\\uninstall.exe\"") },
    ]
}
