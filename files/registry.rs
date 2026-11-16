//! Windows registry read helpers for Omnipage Ultimate 19.

pub const APP_KEY: &str = "Software\\Omnipage\\Omnipage Ultimate 19";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Omnipage Ultimate 19";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Omnipage Ultimate 19") },
        RegValue { name: "Version",     value: String::from("v3.6.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Omnipage Ultimate 19") },
        RegValue { name: "Publisher",       value: String::from("Omnipage") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Omnipage Ultimate 19\\uninstall.exe\"") },
    ]
}
