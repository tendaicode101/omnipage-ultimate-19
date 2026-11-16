//! Static build info for Omnipage Ultimate 19.

pub const BUILD_VERSION: &str  = "v3.6.15";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "22c487f63ae0";
pub const BUILD_TIMESTAMP: u64 = 1728359013;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Omnipage Ultimate 19", BUILD_VERSION, BUILD_CHANNEL)
}
