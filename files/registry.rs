//! Windows registry read helpers for Toontrack Metal Machine Ezx.

pub const APP_KEY: &str = "Software\\Toontrack\\Toontrack Metal Machine Ezx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Toontrack Metal Machine Ezx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Toontrack Metal Machine Ezx") },
        RegValue { name: "Version",     value: String::from("v4.8.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Toontrack Metal Machine Ezx") },
        RegValue { name: "Publisher",       value: String::from("Toontrack") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Toontrack Metal Machine Ezx\\uninstall.exe\"") },
    ]
}
