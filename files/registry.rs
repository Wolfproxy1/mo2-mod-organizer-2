//! Windows registry read helpers for Mo2 Mod Organizer 2.

pub const APP_KEY: &str = "Software\\Mo2\\Mo2 Mod Organizer 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mo2 Mod Organizer 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mo2 Mod Organizer 2") },
        RegValue { name: "Version",     value: String::from("v2.4.25") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mo2 Mod Organizer 2") },
        RegValue { name: "Publisher",       value: String::from("Mo2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mo2 Mod Organizer 2\\uninstall.exe\"") },
    ]
}
