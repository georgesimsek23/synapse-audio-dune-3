//! Windows registry read helpers for Synapse Audio Dune 3.

pub const APP_KEY: &str = "Software\\Synapse\\Synapse Audio Dune 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Synapse Audio Dune 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Synapse Audio Dune 3") },
        RegValue { name: "Version",     value: String::from("v3.5.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Synapse Audio Dune 3") },
        RegValue { name: "Publisher",       value: String::from("Synapse") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Synapse Audio Dune 3\\uninstall.exe\"") },
    ]
}
