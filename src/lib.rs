pub mod api;
pub mod config;
pub mod db;
pub mod error;
pub mod forecast;
pub mod nowcast;
pub mod sigen;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod version_tests {
    use super::VERSION;

    fn is_valid_semver_ident(part: &str) -> bool {
        if part.is_empty() {
            return false;
        }
        if part.chars().all(|c| c.is_ascii_digit()) {
            return part.len() == 1 || !part.starts_with('0');
        }
        part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    }

    fn is_strict_semver(v: &str) -> bool {
        let (core_and_pre, build) = match v.split_once('+') {
            Some((a, b)) => (a, Some(b)),
            None => (v, None),
        };
        if let Some(b) = build {
            if b.is_empty() || !b.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) {
                return false;
            }
        }
        let (core, pre) = match core_and_pre.split_once('-') {
            Some((a, b)) => (a, Some(b)),
            None => (core_and_pre, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return false;
        }
        let core_ok = parts.iter().all(|p| {
            !p.is_empty()
                && p.chars().all(|c| c.is_ascii_digit())
                && (p.len() == 1 || !p.starts_with('0'))
        });
        if !core_ok {
            return false;
        }
        if let Some(pr) = pre {
            if pr.is_empty() || !pr.split('.').all(is_valid_semver_ident) {
                return false;
            }
        }
        true
    }

    #[test]
    fn cargo_and_version_file_match_semver() {
        let file_ver = include_str!("../VERSION").trim();
        assert_eq!(VERSION, file_ver, "Cargo.toml version must match VERSION file");
        assert!(is_strict_semver(VERSION), "VERSION '{VERSION}' must satisfy SemVer 2.0.0");
    }
}
