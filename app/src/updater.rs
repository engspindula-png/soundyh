use serde::Deserialize;
use std::sync::mpsc;
use std::time::Duration;

pub const GITHUB_REPO_OWNER: &str = "engspindula-png";
pub const GITHUB_REPO_NAME: &str = "soundyh";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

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
/// All network, timeout, DNS, or parsing failures are silently ignored so audio & UI never stall.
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
        .build();

    let resp = agent
        .get(&url)
        .set("User-Agent", "Soundyh-App")
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?;

    let release: GithubReleaseResponse = resp.into_json().ok()?;
    let clean_remote = normalize_version_str(&release.tag_name);

    if is_newer_version(CURRENT_VERSION, &clean_remote) {
        let fallback_url = format!(
            "https://github.com/{}/{}/releases/latest",
            GITHUB_REPO_OWNER, GITHUB_REPO_NAME
        );
        Some(UpdateInfo {
            latest_version: clean_remote,
            release_url: release.html_url.unwrap_or(fallback_url),
        })
    } else {
        None
    }
}

fn normalize_version_str(raw: &str) -> String {
    raw.trim()
        .trim_start_matches(['v', 'V'])
        .to_string()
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

/// Opens the given URL in the user's default web browser without flashing a console window.
pub fn open_url_in_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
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
}
