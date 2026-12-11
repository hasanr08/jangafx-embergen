//! Windows registry read helpers for Jangafx Embergen.

pub const APP_KEY: &str = "Software\\Jangafx\\Jangafx Embergen";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Jangafx Embergen";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Jangafx Embergen") },
        RegValue { name: "Version",     value: String::from("v2.2.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Jangafx Embergen") },
        RegValue { name: "Publisher",       value: String::from("Jangafx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Jangafx Embergen\\uninstall.exe\"") },
    ]
}
