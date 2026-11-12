//! Static build info for Maxon Redshift 2026.

pub const BUILD_VERSION: &str  = "v2.2.12";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "b9c0de7d4c4e";
pub const BUILD_TIMESTAMP: u64 = 1701183125;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Maxon Redshift 2026", BUILD_VERSION, BUILD_CHANNEL)
}
