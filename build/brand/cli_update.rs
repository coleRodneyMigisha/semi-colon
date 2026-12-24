//! `semi-colon update` checks GitHub for a newer release; `semi-colon update --apply` installs it.
//!
//! The command line helper has no HTTP client of its own, so it uses `curl` (present on Linux, macOS and
//! Windows 10+), the same tool the installer uses. It never starts the editor.

use anyhow::{Context as _, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const REPO: &str = "coleRodneyMigisha/semi-colon";
/// The version this build was made from (written by build/brand/apply.py).
const CURRENT: &str = include_str!("version.txt");

const HELP: &str = "Check for a new version of semi-colon, and install it.

Usage:
    semi-colon update           Say whether a newer version is out
    semi-colon update --apply   Download and install the newer version

Exit status is 0 when the check worked (whether or not an update exists), and 1 when it failed.";

/// True when the command line is `semi-colon update ...`.
pub fn is_update_command(args: &[String]) -> bool {
    args.get(1).is_some_and(|word| word == "update")
}

pub fn run(args: &[String]) -> Result<()> {
    let mut apply = false;
    for arg in &args[2..] {
        match arg.as_str() {
            "--apply" | "-y" | "--yes" => apply = true,
            "-h" | "--help" | "help" => {
                println!("{HELP}");
                return Ok(());
            }
            other => bail!("unknown option {other:?} for update\n\n{HELP}"),
        }
    }

    let current = CURRENT.trim();
    println!("Checking for updates (this is semi-colon {current})...");
    let latest = latest_version()?;
    if !is_newer(&latest, current) {
        println!("semi-colon {current} is up to date.");
        return Ok(());
    }
    println!("semi-colon {latest} is available (you have {current}).");
    if !apply {
        println!("Run `semi-colon update --apply` to install it.");
        return Ok(());
    }
    install(&latest)
}

fn curl_text(url: &str) -> Result<String> {
    let output = Command::new("curl")
        .args(["-fsSL", "--retry", "3", "--connect-timeout", "15", "-A", "semi-colon", "-H", "Accept: application/vnd.github+json", url])
        .output()
        .context("could not run curl, which `semi-colon update` needs to reach GitHub")?;
    if !output.status.success() {
        bail!("could not reach GitHub ({url}); check the internet connection and try again");
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn latest_version() -> Result<String> {
    let body = curl_text(&format!("https://api.github.com/repos/{REPO}/releases/latest"))?;
    tag_name(&body).context("GitHub's reply did not say which version is latest")
}

/// The `tag_name` field of a release, without a leading "v". (The CLI carries no JSON library.)
fn tag_name(body: &str) -> Option<String> {
    let after = body.split("\"tag_name\"").nth(1)?;
    let after = after.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let tag = &after[..after.find('"')?];
    let tag = tag.trim_start_matches('v');
    // it is printed and put into an address: only what a version is made of
    tag.chars().all(|c| c.is_ascii_alphanumeric() || ".-+".contains(c)).then(|| tag.to_string())
}

fn parts(version: &str) -> Option<[u64; 3]> {
    let core = version.trim().trim_start_matches('v').split(['-', '+']).next()?;
    let mut numbers = core.split('.').map(|part| part.parse::<u64>().ok());
    Some([numbers.next()??, numbers.next()??, numbers.next()??])
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (parts(latest), parts(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn install(latest: &str) -> Result<()> {
    let release_page = format!("https://github.com/{REPO}/releases/tag/v{latest}");
    if cfg!(target_os = "windows") {
        install_windows()
    } else if cfg!(target_os = "macos") {
        // the macOS build is not signed, so it is installed by hand from the .dmg
        println!("On macOS, download the new .dmg and drag semi-colon to Applications: {release_page}");
        Command::new("open").arg(&release_page).status().ok();
        Ok(())
    } else {
        install_linux(&release_page)
    }
}

fn install_linux(release_page: &str) -> Result<()> {
    let exe = std::env::current_exe().and_then(|path| path.canonicalize()).context("cannot tell where semi-colon is installed")?;
    let root = exe.parent().and_then(Path::parent).map(Path::to_path_buf).unwrap_or_default();
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let user_install = home.join(".local/lib/semi-colon.app");
    let installed_here = root.canonicalize().ok() == user_install.canonicalize().ok() && root.is_dir();

    if root.starts_with("/usr") || root.starts_with("/opt") {
        println!(
            "This copy was installed by your package manager, so update it there:\n\n  \
             Debian / Ubuntu: sudo apt update && sudo apt install --only-upgrade semi-colon\n\n\
             Release page: {release_page}"
        );
        return Ok(());
    }
    if !installed_here {
        println!(
            "This copy is not in ~/.local/lib/semi-colon.app, so it is not updated here.\n\
             Install the new version from {release_page}\n\
             or run: curl -fsSL https://github.com/{REPO}/releases/latest/download/install.sh | sh"
        );
        return Ok(());
    }
    println!("Downloading and installing...");
    let status = Command::new("sh")
        .arg("-c")
        .arg(installer_command(&format!("https://github.com/{REPO}/releases/latest/download/install.sh")))
        .stdin(Stdio::null())
        .status()
        .context("could not run the installer")?;
    if !status.success() {
        bail!("the installer did not finish; nothing was changed that a second try cannot fix");
    }
    println!("Updated. Windows that are open keep the old version until you restart them.");
    Ok(())
}

/// Fetch the installer, then run it. Not `curl | sh`: a pipeline reports the status of `sh`, so a
/// download that failed would be called a successful update.
fn installer_command(url: &str) -> String {
    format!("script=$(curl -fsSL '{url}') && printf '%s\\n' \"$script\" | sh")
}

/// The checksum a list (`SHA256SUMS`, or a file's own `.sha256`) gives for `name`.
fn checksum_for(list: &str, name: &str) -> Option<String> {
    list.lines().find_map(|line| {
        let (hash, file) = line.split_once(char::is_whitespace)?;
        (file.trim().trim_start_matches('*') == name).then(|| hash.to_lowercase())
    })
}

fn install_windows() -> Result<()> {
    let name = "semi-colon-windows-x86_64-setup.exe";
    let base = format!("https://github.com/{REPO}/releases/latest/download");
    let dir = std::env::temp_dir().join(format!("semi-colon-update-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let setup = dir.join(name);
    println!("Downloading {name}...");
    let status = Command::new("curl")
        .args(["-fL", "--progress-bar", "-o"])
        .arg(&setup)
        .arg(format!("{base}/{name}"))
        .status()
        .context("could not run curl")?;
    if !status.success() {
        bail!("the download failed; check the internet connection and try again");
    }
    // the Windows build is added to the release after SHA256SUMS is written, with its checksum beside it
    let expected = match checksum_for(&curl_text(&format!("{base}/SHA256SUMS"))?, name) {
        Some(hash) => hash,
        None => checksum_for(&curl_text(&format!("{base}/{name}.sha256"))?, name)
            .context("the release has no checksum for the installer")?,
    };
    let output = Command::new("certutil").arg("-hashfile").arg(&setup).arg("SHA256").output().context("could not check the download")?;
    let actual = String::from_utf8_lossy(&output.stdout)
        .lines()
        .nth(1)
        .map(|line| line.split_whitespace().collect::<String>().to_lowercase())
        .unwrap_or_default();
    if actual != expected {
        bail!("the download is damaged (checksum does not match); try again");
    }
    // the installer replaces this program's own files, so start it and leave
    Command::new(&setup)
        .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/RESTARTAPPLICATIONS"])
        .spawn()
        .context("could not start the installer")?;
    println!("The installer is running in the background; semi-colon reopens when it is done.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_tag() {
        assert_eq!(tag_name(r#"{"url":"x","tag_name": "v0.9.1","name":"y"}"#).as_deref(), Some("0.9.1"));
        assert_eq!(tag_name("{}"), None);
    }

    #[test]
    fn a_tag_that_is_not_a_version_is_ignored() {
        assert_eq!(tag_name(r#"{"tag_name":"v9.9.9-\u001b]0;x\u0007"}"#), None);
        assert_eq!(tag_name(r#"{"tag_name":"v9.9.9-';id;'"}"#), None);
        assert_eq!(tag_name(r#"{"tag_name":"v9.9.9-rc.1"}"#).as_deref(), Some("9.9.9-rc.1"));
    }

    #[test]
    fn finds_a_checksum_in_either_kind_of_list() {
        assert_eq!(checksum_for("AB12  setup.exe\r\n", "setup.exe").as_deref(), Some("ab12"));
        assert_eq!(checksum_for("ab12 *setup.exe\ncd34  other", "setup.exe").as_deref(), Some("ab12"));
        assert_eq!(checksum_for("ab12  other.exe", "setup.exe"), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_download_of_the_installer_is_a_failure() {
        use std::os::unix::fs::PermissionsExt as _;
        let bin = std::env::temp_dir().join(format!("sc-update-{}", std::process::id()));
        std::fs::create_dir_all(&bin).unwrap();
        // a `curl` that stands in for the real one: fails, or hands over a script
        let run = |curl: &str| {
            std::fs::write(bin.join("curl"), curl).unwrap();
            std::fs::set_permissions(bin.join("curl"), std::fs::Permissions::from_mode(0o755)).unwrap();
            let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
            Command::new("sh").arg("-c").arg(installer_command("https://example.invalid/i.sh")).env("PATH", path).status().unwrap().success()
        };
        assert!(!run("#!/bin/sh\nexit 6\n"));
        assert!(!run("#!/bin/sh\necho 'echo half'; exit 18\n"));
        assert!(!run("#!/bin/sh\necho 'exit 3'\n"));
        assert!(run("#!/bin/sh\necho 'exit 0'\n"));
        std::fs::remove_dir_all(bin).unwrap();
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.9.1", "0.9.0"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.9.0", "0.9.0"));
        assert!(!is_newer("0.8.6", "0.9.0"));
        assert!(!is_newer("junk", "0.9.0"));
    }
}
