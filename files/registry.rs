//! Windows registry read helpers for Kofax Power Pdf Standard 5.

pub const APP_KEY: &str = "Software\\Kofax\\Kofax Power Pdf Standard 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kofax Power Pdf Standard 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kofax Power Pdf Standard 5") },
        RegValue { name: "Version",     value: String::from("v2.3.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kofax Power Pdf Standard 5") },
        RegValue { name: "Publisher",       value: String::from("Kofax") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kofax Power Pdf Standard 5\\uninstall.exe\"") },
    ]
}
