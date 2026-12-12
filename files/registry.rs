//! Windows registry read helpers for Vectorworks Architect.

pub const APP_KEY: &str = "Software\\Vectorworks\\Vectorworks Architect";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vectorworks Architect";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vectorworks Architect") },
        RegValue { name: "Version",     value: String::from("v4.5.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vectorworks Architect") },
        RegValue { name: "Publisher",       value: String::from("Vectorworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vectorworks Architect\\uninstall.exe\"") },
    ]
}
