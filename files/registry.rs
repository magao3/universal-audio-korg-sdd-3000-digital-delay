//! Windows registry read helpers for Universal Audio Korg Sdd 3000 Digital Delay.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Korg Sdd 3000 Digital Delay";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Korg Sdd 3000 Digital Delay";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Korg Sdd 3000 Digital Delay") },
        RegValue { name: "Version",     value: String::from("v3.9.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Korg Sdd 3000 Digital Delay") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Korg Sdd 3000 Digital Delay\\uninstall.exe\"") },
    ]
}
