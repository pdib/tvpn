use std::{
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

/// Format a banner given explicit inputs. Useful for tests.
pub fn banner_for(
    name: &str,
    version: &str,
    git_sha: &str,
    target: &str,
    profile: &str,
    build_time_unix: &str,
) -> String {
    format!(
        "{} v{} (git {}, target {}, {}, built {} (unix))",
        name, version, git_sha, target, profile, build_time_unix
    )
}

// Git SHA (short)
pub fn get_git_sha() -> String {
    Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()
        .and_then(|o| {
            if o.status.success() {
                Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "unknown".to_string())
}

pub fn current_time_unix() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

/// Macro that expands in the caller crate to capture its build-time env vars.
#[macro_export]
macro_rules! tvpn_version_banner {
    () => {{
        let name = env!("CARGO_PKG_NAME");
        let ver = env!("CARGO_PKG_VERSION");
        let git = option_env!("GIT_SHA").unwrap_or("unknown");
        let target = option_env!("TARGET_TRIPLE").unwrap_or("unknown");
        let prof = option_env!("BUILD_PROFILE").unwrap_or("unknown");
        let build = option_env!("BUILD_TIME_UNIX").unwrap_or("0");
        format!(
            "{} v{} (git {}, target {}, {}, built {} (unix))",
            name, ver, git, target, prof, build
        )
    }};
}
