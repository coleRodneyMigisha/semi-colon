//! The Update button: checks GitHub for a newer release and installs it in place.
//!
//! Linux (a user install under ~/.local), Windows and macOS are handled; a system package install
//! (apt, dnf, pacman) is not ours to replace, so for those the button shows the command to run.
//! The button is greyed out while there is nothing newer.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use futures::{AsyncReadExt as _, AsyncWriteExt as _};
use gpui::{App, AppContext as _, Context, PromptLevel, Render, Task, Window};
use http_client::{AsyncBody, HttpClient};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};
use ui::{Button, ButtonStyle, LabelSize, Tooltip, prelude::*};
use workspace::{HideStatusItem, StatusItemView, item::ItemHandle};

const REPO: &str = "coleRodneyMigisha/semi-colon";
/// The version this build was made from (written by build/brand/apply.py).
const CURRENT: &str = include_str!("version.txt");
const RECHECK: Duration = Duration::from_secs(6 * 60 * 60);
const RETRY: Duration = Duration::from_secs(10 * 60);

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

#[derive(Clone)]
enum Status {
    Checking,
    UpToDate,
    Available { version: String, release_url: String, assets: Vec<(String, String)> },
    Installing(String),
    Failed(String),
}

pub struct UpdateButton {
    status: Status,
    _checker: Task<()>,
}

impl UpdateButton {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let checker = cx.spawn(async move |this, cx| {
            // let the editor finish starting before the first network call
            cx.background_executor().timer(Duration::from_secs(20)).await;
            loop {
                let client = this.update(cx, |_, cx| cx.http_client()).ok();
                let Some(client) = client else { return };
                let result = cx.background_spawn(check(client)).await;
                // a failed check (no network, a dropped connection) is tried again soon, not in six hours
                let failed = result.is_err();
                let keep_going = this
                    .update(cx, |this, cx| {
                        // never overwrite an install in progress
                        if !matches!(this.status, Status::Installing(_)) {
                            this.status = match result {
                                Ok(Some(found)) => found,
                                Ok(None) => Status::UpToDate,
                                Err(error) => {
                                    log::warn!("update check failed: {error:#}");
                                    Status::UpToDate
                                }
                            };
                        }
                        cx.notify();
                    })
                    .is_ok();
                if !keep_going {
                    return;
                }
                cx.background_executor().timer(if failed { RETRY } else { RECHECK }).await;
            }
        });
        Self { status: Status::Checking, _checker: checker }
    }

    fn click(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Status::Available { version, release_url, assets } = self.status.clone() else {
            return;
        };
        let platform = Platform::current();
        let exe = std::env::current_exe().ok();
        // a system package owns its own files: show the command instead of fighting the package manager
        if platform == Platform::Linux && !linux_user_install(exe.as_deref()) {
            let message = format!(
                "semi-colon {version} is out. This copy was installed by your package manager, so update it there:\n\n\
                 Debian / Ubuntu: sudo apt update && sudo apt install --only-upgrade semi-colon\n\
                 Other systems: run  curl -fsSL https://github.com/{REPO}/releases/latest/download/install.sh | sh"
            );
            let _ = window.prompt(PromptLevel::Info, "Update semi-colon", Some(&message), &["OK"], cx);
            return;
        }
        let Some(asset) = platform.asset_name().and_then(|name| assets.iter().find(|(n, _)| n == name).cloned()) else {
            cx.open_url(&release_url);
            return;
        };
        let sums = assets.iter().find(|(n, _)| n == "SHA256SUMS").cloned();
        // the Windows installer is added to the release later, with its checksum beside it
        let own_sum = assets.iter().find(|(n, _)| *n == format!("{}.sha256", asset.0)).cloned();
        self.status = Status::Installing(version.clone());
        cx.notify();
        let client = cx.http_client();
        let task = cx.background_spawn(async move { install(client, platform, asset, sums, own_sum, exe).await });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            this.update_in(cx, |this, window, cx| match result {
                Ok(restart_path) => {
                    this.status = Status::UpToDate;
                    cx.notify();
                    let answer = window.prompt(
                        PromptLevel::Info,
                        "semi-colon is updated",
                        Some(&format!("Version {version} is in place. Restart now to use it?")),
                        &["Restart now", "Later"],
                        cx,
                    );
                    cx.spawn(async move |_, cx| {
                        if answer.await.ok() == Some(0) {
                            cx.update(|cx| {
                                if let Some(path) = restart_path {
                                    cx.set_restart_path(path);
                                }
                                cx.restart();
                            });
                        }
                    })
                    .detach();
                }
                Err(error) => {
                    log::error!("update failed: {error:#}");
                    this.status = Status::Failed(format!("{error:#}"));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

impl Render for UpdateButton {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (label, enabled, tip) = match &self.status {
            Status::Checking => ("Update".to_string(), false, "Checking for updates…".to_string()),
            Status::UpToDate => ("Update".to_string(), false, "semi-colon is up to date".to_string()),
            Status::Available { version, .. } => (format!("Update to {version}"), true, "Download and install the new version".to_string()),
            Status::Installing(version) => (format!("Installing {version}…"), false, "Installing, this takes a minute".to_string()),
            Status::Failed(error) => ("Update failed".to_string(), true, format!("{error}\nClick to try again")),
        };
        let retry = matches!(self.status, Status::Failed(_));
        Button::new("semi-colon-update", label)
            .style(ButtonStyle::Subtle)
            .label_size(LabelSize::Small)
            .disabled(!enabled)
            .tooltip(Tooltip::text(tip))
            .on_click(cx.listener(move |this, _, window, cx| {
                if retry {
                    this.status = Status::Checking;
                    this._checker = Self::new(cx)._checker;
                    cx.notify();
                    return;
                }
                this.click(window, cx)
            }))
    }
}

impl StatusItemView for UpdateButton {
    fn set_active_pane_item(&mut self, _: Option<&dyn ItemHandle>, _: &mut Window, _: &mut Context<Self>) {}

    fn hide_setting(&self, _: &App) -> Option<HideStatusItem> {
        None
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Platform {
    Linux,
    Windows,
    Mac,
}

impl Platform {
    fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Linux
        }
    }

    fn asset_name(self) -> Option<&'static str> {
        match self {
            Self::Linux => Some("semi-colon-linux-x86_64.tar.gz"),
            Self::Windows => Some("semi-colon-windows-x86_64-setup.exe"),
            Self::Mac => None, // the .dmg is not signed: open the release page instead
        }
    }
}

/// True for the ~/.local portable install (the app folder is ours to replace), false for /usr package installs.
fn linux_user_install(exe: Option<&Path>) -> bool {
    let Some(root) = exe.and_then(|e| e.parent()).and_then(|p| p.parent()) else {
        return false;
    };
    !root.starts_with("/usr") && root.file_name().is_some_and(|n| n == "semi-colon.app")
        && root.parent().is_some_and(|p| std::fs::metadata(p).is_ok_and(|m| !m.permissions().readonly()))
}

async fn get_text(client: &Arc<dyn HttpClient>, url: &str) -> Result<String> {
    let mut response = client.get(url, AsyncBody::default(), true).await?;
    if !response.status().is_success() {
        bail!("{url}: HTTP {}", response.status());
    }
    let mut text = String::new();
    response.body_mut().read_to_string(&mut text).await?;
    Ok(text)
}

fn newer(latest: &str, current: &str) -> bool {
    match (semver::Version::parse(latest.trim().trim_start_matches('v')), semver::Version::parse(current.trim())) {
        (Ok(latest), Ok(current)) => latest > current,
        _ => false,
    }
}

async fn check(client: Arc<dyn HttpClient>) -> Result<Option<Status>> {
    let body = get_text(&client, &format!("https://api.github.com/repos/{REPO}/releases/latest")).await?;
    let release: Release = serde_json::from_str(&body).context("reading the release list")?;
    let version = release.tag_name.trim_start_matches('v').to_string();
    if !newer(&version, CURRENT) {
        return Ok(None);
    }
    Ok(Some(Status::Available {
        version,
        release_url: release.html_url,
        assets: release
            .assets
            .into_iter()
            .filter(|a| trusted_download(&a.browser_download_url))
            .map(|a| (a.name, a.browser_download_url))
            .collect(),
    }))
}

/// Only files attached to this repository's own releases are downloaded.
fn trusted_download(url: &str) -> bool {
    url.strip_prefix(&format!("https://github.com/{REPO}/releases/download/"))
        .is_some_and(|rest| !rest.is_empty() && !rest.contains(".."))
}

/// Where the download goes. On Linux, a fresh folder beside the installed copy (in the user's own
/// ~/.local/lib), never a guessable name in the shared /tmp, where another user could swap the file
/// between the checksum and the install. Elsewhere, the user's own temporary folder.
fn download_dir(platform: Platform, exe: Option<&Path>) -> Result<PathBuf> {
    let dir = match platform {
        Platform::Linux => exe
            .and_then(|exe| exe.parent()?.parent()?.parent())
            .context("cannot tell where semi-colon is installed")?
            .join(".semi-colon.download"),
        _ => std::env::temp_dir().join(format!("semi-colon-update-{}", std::process::id())),
    };
    let _ = std::fs::remove_dir_all(&dir);
    // create_dir, not create_dir_all: fail if something else made it in the meantime
    std::fs::create_dir(&dir).with_context(|| format!("could not make {}", dir.display()))?;
    Ok(dir)
}

async fn download(client: &Arc<dyn HttpClient>, url: &str, to: &Path) -> Result<()> {
    let mut response = client.get(url, AsyncBody::default(), true).await?;
    if !response.status().is_success() {
        bail!("download failed: HTTP {}", response.status());
    }
    let mut file = smol::fs::File::create(to).await?;
    smol::io::copy(response.body_mut(), &mut file).await?;
    file.flush().await?;
    Ok(())
}

/// The checksum a list (`SHA256SUMS`, or a file's own `.sha256`) gives for `name`.
fn checksum_for<'a>(list: &'a str, name: &str) -> Option<&'a str> {
    list.lines().find_map(|line| {
        let (hash, file_name) = line.split_once(char::is_whitespace)?;
        (file_name.trim().trim_start_matches('*') == name).then_some(hash)
    })
}

fn verify(file: &Path, name: &str, sums: &str) -> Result<()> {
    let expected = checksum_for(sums, name).context("the release has no checksum for this file")?;
    let actual = format!("{:x}", Sha256::digest(std::fs::read(file)?));
    if actual != expected.to_lowercase() {
        bail!("the download is damaged (checksum does not match); try again");
    }
    Ok(())
}

/// Download, check and put the new version in place. Returns the path to restart from, if it changed.
async fn install(
    client: Arc<dyn HttpClient>,
    platform: Platform,
    asset: (String, String),
    sums: Option<(String, String)>,
    own_sum: Option<(String, String)>,
    exe: Option<PathBuf>,
) -> Result<Option<PathBuf>> {
    let (name, url) = asset;
    // never install what cannot be checked
    let (_, sums_url) = sums.context("the release has no checksum list (SHA256SUMS), so the download cannot be checked")?;
    let work = download_dir(platform, exe.as_deref())?;
    let file = work.join(&name);
    download(&client, &url, &file).await?;
    let mut list = get_text(&client, &sums_url).await?;
    if checksum_for(&list, &name).is_none()
        && let Some((_, url)) = own_sum
    {
        list = get_text(&client, &url).await?;
    }
    if let Err(error) = verify(&file, &name, &list) {
        let _ = std::fs::remove_dir_all(&work);
        return Err(error);
    }
    match platform {
        Platform::Linux => {
            let outcome = install_linux(&file, exe.as_deref());
            let _ = std::fs::remove_dir_all(&work);
            outcome
        }
        // the installer is still running from this folder when we return: leave it for the system's temp cleanup
        Platform::Windows => install_windows(&file).map(|()| None),
        Platform::Mac => bail!("macOS updates are installed from the .dmg"),
    }
}

fn install_linux(tarball: &Path, exe: Option<&Path>) -> Result<Option<PathBuf>> {
    let exe = exe.context("cannot tell where semi-colon is installed")?;
    let root = exe.parent().and_then(|p| p.parent()).context("unexpected install layout")?.to_path_buf();
    let parent = root.parent().context("unexpected install layout")?.to_path_buf();
    let staging = parent.join(".semi-colon.update");
    let old = parent.join(".semi-colon.old");
    let _ = std::fs::remove_dir_all(&staging);
    let _ = std::fs::remove_dir_all(&old);
    std::fs::create_dir_all(&staging)?;
    let status = std::process::Command::new("tar").arg("xzf").arg(tarball).arg("-C").arg(&staging).status()?;
    if !status.success() {
        bail!("could not unpack the new version");
    }
    let fresh = staging.join("semi-colon.app");
    if !fresh.join("libexec/semi-colon-editor").is_file() {
        bail!("the download does not look like semi-colon");
    }
    // the sound library: use ours only if the system has none
    let fallback = fresh.join("lib-fallback/libasound.so.2");
    let has_system_alsa = ["/usr/lib", "/usr/lib64", "/usr/lib/x86_64-linux-gnu", "/lib64", "/lib/x86_64-linux-gnu"]
        .iter()
        .any(|dir| Path::new(dir).join("libasound.so.2").exists());
    if fallback.is_file() && !has_system_alsa {
        std::fs::copy(&fallback, fresh.join("lib/libasound.so.2"))?;
    }
    let _ = std::fs::remove_dir_all(fresh.join("lib-fallback"));
    std::fs::rename(&root, &old)?;
    if let Err(error) = std::fs::rename(&fresh, &root) {
        let _ = std::fs::rename(&old, &root);
        return Err(error).context("could not put the new version in place");
    }
    let _ = std::fs::remove_dir_all(&old);
    let _ = std::fs::remove_dir_all(&staging);
    Ok(Some(root.join("libexec/semi-colon-editor")))
}

fn install_windows(setup: &Path) -> Result<()> {
    // Inno Setup: replace the files quietly, then start the editor again
    std::process::Command::new(setup)
        .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/RESTARTAPPLICATIONS"])
        .spawn()
        .context("could not start the installer")?;
    Ok(())
}
