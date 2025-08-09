use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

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

pub fn current_time_formatted() -> String {
    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    // Convert Unix timestamp to UTC date/time without external deps
    // This is a simplified implementation for years 1970-2100
    let days_since_epoch = unix_secs / 86400;
    let seconds_in_day = unix_secs % 86400;

    // Calculate year (accounting for leap years)
    let mut year = 1970;
    let mut remaining_days = days_since_epoch;

    loop {
        let days_in_year = if is_leap_year(year) { 366 } else { 365 };
        if remaining_days < days_in_year {
            break;
        }
        remaining_days -= days_in_year;
        year += 1;
    }

    // Calculate month and day
    let days_in_months = if is_leap_year(year) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };

    let mut month = 1;
    let mut day_in_month = remaining_days + 1;

    for &days_in_month in &days_in_months {
        if day_in_month <= days_in_month {
            break;
        }
        day_in_month -= days_in_month;
        month += 1;
    }

    // Calculate time
    let hour = seconds_in_day / 3600;
    let minute = (seconds_in_day % 3600) / 60;
    let second = seconds_in_day % 60;

    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        year, month, day_in_month, hour, minute, second
    )
}

fn is_leap_year(year: u64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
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
        let build = option_env!("BUILD_TIME").unwrap_or("0");
        format!(
            "{} v{} (git {}, target {}, {}, built {})",
            name, ver, git, target, prof, build
        )
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_current_time_formatted() {
        let formatted = current_time_formatted();
        println!("Formatted time: {}", formatted);

        // Should match YYYYMMDD-hhmmss pattern
        assert_eq!(formatted.len(), 15); // YYYYMMDD-hhmmss = 15 chars
        assert_eq!(formatted.chars().nth(8), Some('-')); // Dash at position 8

        // Should be all digits except the dash
        let without_dash = formatted.replace('-', "");
        assert!(without_dash.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_leap_year() {
        assert!(is_leap_year(2000)); // Divisible by 400
        assert!(is_leap_year(2004)); // Divisible by 4, not by 100
        assert!(!is_leap_year(1900)); // Divisible by 100, not by 400
        assert!(!is_leap_year(2001)); // Not divisible by 4
    }
}
