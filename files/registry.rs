//! Windows registry read helpers for Fxhome Photokey 9.

pub const APP_KEY: &str = "Software\\Fxhome\\Fxhome Photokey 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fxhome Photokey 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fxhome Photokey 9") },
        RegValue { name: "Version",     value: String::from("v3.5.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fxhome Photokey 9") },
        RegValue { name: "Publisher",       value: String::from("Fxhome") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fxhome Photokey 9\\uninstall.exe\"") },
    ]
}
