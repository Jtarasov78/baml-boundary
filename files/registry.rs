//! Windows registry read helpers for Baml Boundary.

pub const APP_KEY: &str = "Software\\Baml\\Baml Boundary";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Baml Boundary";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Baml Boundary") },
        RegValue { name: "Version",     value: String::from("v4.6.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Baml Boundary") },
        RegValue { name: "Publisher",       value: String::from("Baml") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Baml Boundary\\uninstall.exe\"") },
    ]
}
