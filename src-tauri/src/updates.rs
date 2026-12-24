use semver::Version;
use serde::Deserialize;
use std::{process::Stdio, time::Duration};
use tokio::{process::Command, time::timeout};

const ENDPOINT: &str = "repos/rogier-stegeman/r-clipboard/releases/latest";
const RELEASES: &str = "https://github.com/rogier-stegeman/r-clipboard/releases";
const TIMEOUT: Duration = Duration::from_secs(8);
const UNAVAILABLE: &str = "Could not reach GitHub. Try again later.";
const PRIVATE: &str =
    "Private releases require GitHub CLI access. Sign in with gh auth login or open Releases.";
const INVALID: &str = "Could not read the latest release version.";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

impl Release {
    fn newer_than(&self, installed: &Version) -> Result<Option<String>, &'static str> {
        if self.draft || self.prerelease {
            return Ok(None);
        }
        let tag = self.tag_name.strip_prefix('v').unwrap_or(&self.tag_name);
        let version = Version::parse(tag).map_err(|_| INVALID)?;
        Ok(
            (version.pre.is_empty() && version.cmp_precedence(installed).is_gt())
                .then(|| version.to_string()),
        )
    }
}

// GitHub returns 404 for private repos. Let gh handle authentication without
// exposing tokens to the app or requiring a checkout on the user's machine.
async fn private_release() -> Result<Release, &'static str> {
    let mut gh = Command::new("gh");
    #[cfg(windows)]
    gh.creation_flags(0x08000000); // CREATE_NO_WINDOW
    gh.args(["api", "--hostname", "github.com", ENDPOINT])
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let output = timeout(TIMEOUT, gh.output())
        .await
        .map_err(|_| UNAVAILABLE)?
        .map_err(|_| PRIVATE)?;
    if !output.status.success() {
        return Err(PRIVATE);
    }
    serde_json::from_slice(&output.stdout).map_err(|_| INVALID)
}

async fn latest_release() -> Result<Release, &'static str> {
    let response = reqwest::Client::builder()
        .user_agent("r-clipboard")
        .timeout(TIMEOUT)
        .build()
        .map_err(|_| UNAVAILABLE)?
        .get(format!("https://api.github.com/{ENDPOINT}"))
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    match response.status().as_u16() {
        200 => response.json().await.map_err(|_| INVALID),
        404 => private_release().await,
        403 | 429 => Err("GitHub limited update checks. Try again later."),
        _ => Err(UNAVAILABLE),
    }
}

#[tauri::command]
pub async fn check_for_updates(app: tauri::AppHandle) -> Result<Option<String>, &'static str> {
    latest_release()
        .await?
        .newer_than(&app.package_info().version)
}

#[tauri::command(async)]
pub fn open_releases() -> Result<(), &'static str> {
    // Never open a URL supplied by the release response or webview.
    open::that_detached(RELEASES).map_err(|_| "Could not open GitHub Releases in your browser.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str) -> Release {
        Release {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
        }
    }

    #[test]
    fn compares_release_versions_numerically() {
        let installed = Version::new(0, 9, 0);
        for tag in ["v0.10.0", "0.10.0"] {
            assert_eq!(
                release(tag).newer_than(&installed).unwrap().as_deref(),
                Some("0.10.0")
            );
        }
        for tag in ["v0.8.0", "v0.9.0", "v0.9.0+build2", "v1.0.0-beta.1"] {
            assert_eq!(release(tag).newer_than(&installed), Ok(None));
        }
        assert_eq!(release("latest").newer_than(&installed), Err(INVALID));
    }

    #[test]
    fn skips_unpublished_and_preview_releases() {
        let installed = Version::new(0, 3, 0);
        let draft = Release {
            draft: true,
            ..release("v1.0.0")
        };
        let preview = Release {
            prerelease: true,
            ..release("v1.0.0")
        };
        assert_eq!(draft.newer_than(&installed), Ok(None));
        assert_eq!(preview.newer_than(&installed), Ok(None));
    }
}
