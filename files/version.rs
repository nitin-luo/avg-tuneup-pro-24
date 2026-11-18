//! Static build info for Avg Tuneup Pro 24.

pub const BUILD_VERSION: &str  = "v4.2.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "4bac68f5bd25";
pub const BUILD_TIMESTAMP: u64 = 1746586260;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Avg Tuneup Pro 24", BUILD_VERSION, BUILD_CHANNEL)
}
