//! Windows registry read helpers for Aomei Partition Assistant Pro 10.

pub const APP_KEY: &str = "Software\\Aomei\\Aomei Partition Assistant Pro 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Aomei Partition Assistant Pro 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Aomei Partition Assistant Pro 10") },
        RegValue { name: "Version",     value: String::from("v1.5.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Aomei Partition Assistant Pro 10") },
        RegValue { name: "Publisher",       value: String::from("Aomei") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Aomei Partition Assistant Pro 10\\uninstall.exe\"") },
    ]
}
