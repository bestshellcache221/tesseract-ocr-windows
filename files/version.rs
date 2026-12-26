//! Static build info for Tesseract Ocr Windows.

pub const BUILD_VERSION: &str  = "v1.7.13";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "8cf72b9fc67e";
pub const BUILD_TIMESTAMP: u64 = 1715675714;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Tesseract Ocr Windows", BUILD_VERSION, BUILD_CHANNEL)
}
