//! Static build info for Synapse Audio Dune 3.

pub const BUILD_VERSION: &str  = "v3.5.6";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "0acdba46d877";
pub const BUILD_TIMESTAMP: u64 = 1732310122;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Synapse Audio Dune 3", BUILD_VERSION, BUILD_CHANNEL)
}
