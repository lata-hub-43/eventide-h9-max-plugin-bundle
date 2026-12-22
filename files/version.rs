//! Static build info for Eventide H9 Max Plugin Bundle.

pub const BUILD_VERSION: &str  = "v2.1.13";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "2597fd4f85bf";
pub const BUILD_TIMESTAMP: u64 = 1742277343;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Eventide H9 Max Plugin Bundle", BUILD_VERSION, BUILD_CHANNEL)
}
