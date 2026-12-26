//! Windows registry read helpers for Tesseract Ocr Windows.

pub const APP_KEY: &str = "Software\\Tesseract\\Tesseract Ocr Windows";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tesseract Ocr Windows";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tesseract Ocr Windows") },
        RegValue { name: "Version",     value: String::from("v1.7.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tesseract Ocr Windows") },
        RegValue { name: "Publisher",       value: String::from("Tesseract") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tesseract Ocr Windows\\uninstall.exe\"") },
    ]
}
