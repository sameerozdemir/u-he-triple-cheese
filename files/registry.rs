//! Windows registry read helpers for U He Triple Cheese.

pub const APP_KEY: &str = "Software\\U\\U He Triple Cheese";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\U He Triple Cheese";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\U He Triple Cheese") },
        RegValue { name: "Version",     value: String::from("v2.7.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("U He Triple Cheese") },
        RegValue { name: "Publisher",       value: String::from("U") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\U He Triple Cheese\\uninstall.exe\"") },
    ]
}
