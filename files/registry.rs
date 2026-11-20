//! Windows registry read helpers for Microsoft Visio.

pub const APP_KEY: &str = "Software\\Microsoft\\Microsoft Visio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Microsoft Visio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Microsoft Visio") },
        RegValue { name: "Version",     value: String::from("v4.7.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Microsoft Visio") },
        RegValue { name: "Publisher",       value: String::from("Microsoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Microsoft Visio\\uninstall.exe\"") },
    ]
}
