//! Windows registry read helpers for Serum 2 Synth.

pub const APP_KEY: &str = "Software\\Serum\\Serum 2 Synth";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Serum 2 Synth";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Serum 2 Synth") },
        RegValue { name: "Version",     value: String::from("v2.2.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Serum 2 Synth") },
        RegValue { name: "Publisher",       value: String::from("Serum") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Serum 2 Synth\\uninstall.exe\"") },
    ]
}
