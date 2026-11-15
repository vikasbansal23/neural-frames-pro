//! Windows registry read helpers for Neural Frames Pro.

pub const APP_KEY: &str = "Software\\Neural\\Neural Frames Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Neural Frames Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Neural Frames Pro") },
        RegValue { name: "Version",     value: String::from("v4.3.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Neural Frames Pro") },
        RegValue { name: "Publisher",       value: String::from("Neural") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Neural Frames Pro\\uninstall.exe\"") },
    ]
}
