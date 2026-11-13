//! Windows registry read helpers for Vmware Workstation Pro 17.

pub const APP_KEY: &str = "Software\\Vmware\\Vmware Workstation Pro 17";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vmware Workstation Pro 17";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vmware Workstation Pro 17") },
        RegValue { name: "Version",     value: String::from("v2.7.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vmware Workstation Pro 17") },
        RegValue { name: "Publisher",       value: String::from("Vmware") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vmware Workstation Pro 17\\uninstall.exe\"") },
    ]
}
