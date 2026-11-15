//! Static build info for Neural Frames Pro.

pub const BUILD_VERSION: &str  = "v4.3.9";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "b399f92f6ce4";
pub const BUILD_TIMESTAMP: u64 = 1787689726;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Neural Frames Pro", BUILD_VERSION, BUILD_CHANNEL)
}
