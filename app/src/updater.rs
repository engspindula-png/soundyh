use serde::Deserialize;
use std::io::Read;
use std::sync::mpsc;
use std::time::Duration;

pub const GITHUB_REPO_OWNER: &str = "engspindula-png";
pub const GITHUB_REPO_NAME: &str = "soundyh";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

const ALLOWED_RELEASE_URL_PREFIX: &str = "https://github.com/engspindula-png/soundyh/releases/";
const FALLBACK_RELEASE_URL: &str = "https://github.com/engspindula-png/soundyh/releases/latest";
const MAX_RESPONSE_BYTES: u64 = 64 * 1024; // 64 KiB cap for GitHub release JSON
const MAX_URL_LEN: usize = 256;

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub latest_version: String,
    pub release_url: String,
}

#[derive(Debug, Deserialize)]
struct GithubReleaseResponse {
    tag_name: String,
    html_url: Option<String>,
}

/// Spawns a non-blocking background thread to check GitHub Releases for a newer version.
/// All network, timeout, DNS, TLS, or parsing failures are silently ignored so audio & UI never stall.
pub fn spawn_update_check() -> mpsc::Receiver<UpdateInfo> {
    let (tx, rx) = mpsc::channel();

    std::thread::spawn(move || {
        if let Some(info) = fetch_latest_update() {
            let _ = tx.send(info);
        }
    });

    rx
}

fn fetch_latest_update() -> Option<UpdateInfo> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        GITHUB_REPO_OWNER, GITHUB_REPO_NAME
    );

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(4))
        .redirects(3)
        .build();

    let resp = agent
        .get(&url)
        .set("User-Agent", "Soundyh-App")
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?;

    // Enforce strict 64 KiB body limit to avoid excessive memory allocation from untrusted responses
    let mut limited_body = Vec::new();
    resp.into_reader()
        .take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut limited_body)
        .ok()?;
    if limited_body.len() as u64 > MAX_RESPONSE_BYTES {
        return None;
    }

    let release: GithubReleaseResponse = serde_json::from_slice(&limited_body).ok()?;
    let clean_remote = normalize_version_str(&release.tag_name);

    if is_newer_version(CURRENT_VERSION, &clean_remote) {
        let safe_url = release
            .html_url
            .as_deref()
            .and_then(validate_release_url)
            .unwrap_or(FALLBACK_RELEASE_URL)
            .to_string();

        Some(UpdateInfo {
            latest_version: clean_remote,
            release_url: safe_url,
        })
    } else {
        None
    }
}

/// Strictly validates that a URL points to an official Soundyh GitHub Release page and contains
/// no shell metacharacters, query/fragment injection, traversal segments, or control characters.
pub fn validate_release_url(url: &str) -> Option<&str> {
    if url.len() > MAX_URL_LEN || !url.starts_with(ALLOWED_RELEASE_URL_PREFIX) {
        return None;
    }
    let suffix = &url[ALLOWED_RELEASE_URL_PREFIX.len()..];
    if suffix.is_empty() || suffix.contains("..") {
        return None;
    }
    if !suffix
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'/' | b'~'))
    {
        return None;
    }
    Some(url)
}

fn normalize_version_str(raw: &str) -> String {
    raw.trim().trim_start_matches(['v', 'V']).to_string()
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = normalize_version_str(raw);
    let core = clean.split('-').next().unwrap_or(&clean);
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// Opens a validated Soundyh release URL in the default browser WITHOUT invoking cmd.exe / shell.
pub fn open_url_in_browser(url: &str) {
    let Some(safe_url) = validate_release_url(url) else {
        return;
    };

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // Invoke url.dll FileProtocolHandler directly via rundll32.exe (no cmd.exe shell parsing)
        let _ = std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", safe_url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(safe_url).spawn();
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(safe_url).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("1.0.0", "v1.0.1"));
        assert!(is_newer_version("1.0.0", "v1.1.0"));
        assert!(is_newer_version("1.0.0", "2.0.0"));
        assert!(is_newer_version("1.2.0", "v1.10.0"));
        assert!(!is_newer_version("1.0.0", "v1.0.0"));
        assert!(!is_newer_version("1.2.0", "v1.1.9"));
        assert!(!is_newer_version("1.0.0", "invalid"));
    }

    #[test]
    fn test_release_url_strict_validation() {
        assert_eq!(
            validate_release_url("https://github.com/engspindula-png/soundyh/releases/tag/v1.0.1"),
            Some("https://github.com/engspindula-png/soundyh/releases/tag/v1.0.1")
        );
        assert_eq!(
            validate_release_url("https://github.com/engspindula-png/soundyh/releases/latest"),
            Some("https://github.com/engspindula-png/soundyh/releases/latest")
        );

        // Reject shell metacharacters, injection, wrong host, wrong scheme, traversal, or overflow
        let invalid_urls = [
            "https://github.com/engspindula-png/soundyh/releases/tag/v1.0.1&calc.exe",
            "https://github.com/engspindula-png/soundyh/releases/tag/v1.0.1|whoami",
            "https://github.com/engspindula-png/soundyh/releases/tag/%TEMP%",
            "https://github.com/engspindula-png/soundyh/releases/tag/v1.0.1;ls",
            "https://github.com/engspindula-png/soundyh/releases/tag/v1.0.1\"foo",
            "https://github.com/engspindula-png/soundyh/releases/tag/v1.0.1 foo",
            "https://github.com/engspindula-png/soundyh/releases/../issues",
            "https://github.com/engspindula-png/soundyh/releases/",
            "http://github.com/engspindula-png/soundyh/releases/latest",
            "https://evil.example/engspindula-png/soundyh/releases/latest",
            "file:///C:/Windows/System32/calc.exe",
            "\\\\evil-server\\share\\payload.exe",
        ];
        for bad in invalid_urls {
            assert!(
                validate_release_url(bad).is_none(),
                "Expected URL to be rejected: {bad}"
            );
        }

        let too_long = format!("{}{}", ALLOWED_RELEASE_URL_PREFIX, "a".repeat(300));
        assert!(validate_release_url(&too_long).is_none());
    }
}
