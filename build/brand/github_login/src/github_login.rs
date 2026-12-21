//! Sign in to GitHub from the editor, so pushing, pulling and fetching over HTTPS just work.
//!
//! "github: sign in" (command palette) runs GitHub's device flow: the editor shows a one-time code,
//! opens github.com/login/device, the user approves, and the token goes in the system keychain.
//! git's askpass prompts for github.com are then answered from the keychain; with no token saved,
//! the push or pull starts the sign-in instead of failing quietly.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use askpass::EncryptedPassword;
use futures::{AsyncReadExt as _, channel::oneshot};
use gpui::{Action as _, App, AsyncApp, ClipboardItem, Context, PromptLevel, Window, actions};
use http_client::{AsyncBody, HttpClient};
use serde::Deserialize;
use std::sync::Arc;
use workspace::{Toast, Workspace, notifications::NotificationId};

actions!(github, [SignIn, SignOut, Publish, MergeBranch, AbortMerge, RevertCommit, AbortRevert, RebaseBranch, ContinueRebase, AbortRebase, DeleteTag, SetIdentity]);

/// The public Client ID of the semi-colon OAuth App (device flow enabled). It is not a secret.
const CLIENT_ID: &str = "Ov23liyWb2rBjGzWquvs";
const KEY: &str = "https://github.com/semi-colon-sign-in";
const SCOPE: &str = "repo";

struct SignInToast;

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &SignIn, window, cx| sign_in(workspace, window, cx));
        workspace.register_action(|workspace, _: &SignOut, _, cx| sign_out(workspace, cx));
        workspace.register_action(|workspace, _: &Publish, window, cx| publish(workspace, window, cx));
    })
    .detach();
}

/// Start the sign-in from code that has a window but no workspace in hand.
pub fn request_sign_in(window: &mut Window, cx: &mut App) {
    window.dispatch_action(SignIn.boxed_clone(), cx);
}

/// Start "set up version control" (init, first commit, optionally GitHub) from code with only a window.
pub fn request_publish(window: &mut Window, cx: &mut App) {
    window.dispatch_action(Publish.boxed_clone(), cx);
}

enum Ask {
    User,
    Password,
}

fn classify(prompt: &str) -> Option<Ask> {
    let prompt = prompt.trim_start();
    if prompt.starts_with("Username for 'https://github.com") {
        Some(Ask::User)
    } else if prompt.starts_with("Password for 'https://") && prompt.contains("github.com") {
        Some(Ask::Password)
    } else {
        None
    }
}

/// Answer one of git's prompts from the saved sign-in.
/// `other` gets every prompt that is not for github.com, `unsigned` a github.com prompt with no token saved.
pub fn answer(
    prompt: String,
    tx: oneshot::Sender<EncryptedPassword>,
    cx: &mut AsyncApp,
    other: impl FnOnce(oneshot::Sender<EncryptedPassword>, &mut AsyncApp) + 'static,
    unsigned: impl FnOnce(&mut AsyncApp) + 'static,
) {
    let Some(ask) = classify(&prompt) else {
        other(tx, cx);
        return;
    };
    let read = cx.update(|cx| cx.read_credentials(KEY));
    cx.spawn(async move |cx| {
        match read.await {
            Ok(Some((user, token))) => {
                let text = match ask {
                    Ask::User => user,
                    Ask::Password => String::from_utf8(token).unwrap_or_default(),
                };
                if let Ok(password) = EncryptedPassword::try_from(text.as_str()) {
                    tx.send(password).ok();
                }
            }
            _ => {
                // dropping the sender ends this git command; the sign-in takes over
                drop(tx);
                unsigned(cx);
            }
        }
    })
    .detach();
}

#[derive(Deserialize)]
struct DeviceCode {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    interval: u64,
}

#[derive(Deserialize)]
struct TokenReply {
    access_token: Option<String>,
    error: Option<String>,
    interval: Option<u64>,
}

async fn post_form(client: &Arc<dyn HttpClient>, url: &str, form: String) -> Result<String> {
    let request = http_client::Request::builder()
        .method(http_client::Method::POST)
        .uri(url)
        .header("Accept", "application/json")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("User-Agent", "semi-colon")
        .body(AsyncBody::from(form))?;
    let mut response = client.send(request).await?;
    let mut text = String::new();
    response.body_mut().read_to_string(&mut text).await?;
    if !response.status().is_success() {
        bail!("{url}: HTTP {} {text}", response.status());
    }
    Ok(text)
}

struct Profile {
    login: String,
    name: String,
    email: String,
}

async fn profile(client: &Arc<dyn HttpClient>, token: &str) -> Result<Profile> {
    let request = http_client::Request::builder()
        .uri("https://api.github.com/user")
        .header("Accept", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .header("User-Agent", "semi-colon")
        .body(AsyncBody::default())?;
    let mut response = client.send(request).await?;
    let mut text = String::new();
    response.body_mut().read_to_string(&mut text).await?;
    let value: serde_json::Value = serde_json::from_str(&text)?;
    let login = value["login"].as_str().map(str::to_string).context("GitHub did not say who you are")?;
    let name = value["name"].as_str().filter(|n| !n.trim().is_empty()).unwrap_or(&login).to_string();
    // a private email address cannot be read, so use GitHub's own no-reply address, which GitHub links to the account
    let email = match value["email"].as_str().filter(|e| !e.is_empty()) {
        Some(email) => email.to_string(),
        None => format!("{}+{login}@users.noreply.github.com", value["id"].as_u64().unwrap_or_default()),
    };
    Ok(Profile { login, name, email })
}

/// The saved GitHub token, if the user has signed in.
pub fn saved_token(cx: &App) -> gpui::Task<Option<String>> {
    let read = cx.read_credentials(KEY);
    cx.spawn(async move |_| read.await.ok().flatten().and_then(|(_, token)| String::from_utf8(token).ok()))
}

pub fn say(workspace: &mut Workspace, message: impl Into<String>, keep: bool, cx: &mut Context<Workspace>) {
    let toast = Toast::new(NotificationId::unique::<SignInToast>(), message.into());
    workspace.show_toast(if keep { toast } else { toast.autohide() }, cx);
}

fn sign_in(_: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let client = cx.http_client();
    cx.spawn_in(window, async move |workspace, cx| {
        let cancelled = Arc::new(AtomicBool::new(false));
        let outcome: Result<Profile> = async {
            let text = post_form(
                &client,
                "https://github.com/login/device/code",
                format!("client_id={CLIENT_ID}&scope={SCOPE}"),
            )
            .await
            .context("GitHub would not start a sign-in (is Device Flow enabled on the OAuth App?)")?;
            let code: DeviceCode = serde_json::from_str(&text).context("reading GitHub's reply")?;
            let (shown, page) = (code.user_code.clone(), code.verification_uri.clone());
            let stop = cancelled.clone();
            workspace.update_in(cx, |workspace, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(shown.clone()));
                // the code stays on screen in a toast until the sign-in ends; the dialog is the first thing the user sees
                say(
                    workspace,
                    format!("GitHub sign-in code: {shown}. Enter it at {page}. This window finishes the sign-in by itself."),
                    true,
                    cx,
                );
                let answer = window.prompt(
                    PromptLevel::Info,
                    &format!("Your GitHub code is {shown}"),
                    Some(&format!(
                        "GitHub will ask for this code. It is copied already; paste it, or type it:\n\n        {shown}\n\n\
                         1. Press \"Copy code and open GitHub\".\n\
                         2. On the GitHub page, enter the code above and press Continue, then Authorize.\n\
                         3. Come back here: semi-colon finishes the sign-in by itself.\n\n\
                         If you close the page, open {page} again; the code is also in the message at the bottom."
                    )),
                    &["Copy code and open GitHub", "Cancel sign-in"],
                    cx,
                );
                let (shown, page) = (shown.clone(), page.clone());
                cx.spawn(async move |_, cx| {
                    if answer.await.ok() == Some(0) {
                        cx.update(|cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(shown));
                            cx.open_url(&page);
                        });
                    } else {
                        stop.store(true, Ordering::SeqCst);
                    }
                })
                .detach();
            })?;

            let mut interval = code.interval.max(5);
            let mut waited = 0;
            let token = loop {
                cx.background_executor().timer(Duration::from_secs(interval)).await;
                if cancelled.load(Ordering::SeqCst) {
                    bail!("sign-in cancelled");
                }
                waited += interval;
                if waited > code.expires_in {
                    bail!("the sign-in code expired: run github: sign in again");
                }
                let text = post_form(
                    &client,
                    "https://github.com/login/oauth/access_token",
                    format!(
                        "client_id={CLIENT_ID}&device_code={}&grant_type=urn:ietf:params:oauth:grant-type:device_code",
                        code.device_code
                    ),
                )
                .await?;
                let reply: TokenReply = serde_json::from_str(&text).context("reading GitHub's reply")?;
                if let Some(token) = reply.access_token {
                    break token;
                }
                match reply.error.as_deref() {
                    Some("authorization_pending") => {}
                    Some("slow_down") => interval = reply.interval.unwrap_or(interval + 5),
                    Some("access_denied") => bail!("sign-in was declined on GitHub"),
                    Some("expired_token") => bail!("the sign-in code expired: run github: sign in again"),
                    other => bail!("GitHub said: {}", other.unwrap_or("nothing useful")),
                }
            };

            let who = match profile(&client, &token).await {
                Ok(who) => who,
                Err(_) => Profile { login: "x-access-token".into(), name: String::new(), email: String::new() },
            };
            let write = cx.update(|_, cx| cx.write_credentials(KEY, &who.login, token.as_bytes()))?;
            write.await.context("no system keychain to keep the sign-in in")?;
            // commits need a name and an email: take them from the GitHub account if git has none
            if !who.name.is_empty() {
                let (name, email) = (who.name.clone(), who.email.clone());
                cx.background_executor()
                    .spawn(async move {
                        if global_identity().is_none() {
                            set_identity(&name, &email).ok();
                        }
                    })
                    .await;
            }
            Ok(who)
        }
        .await;

        workspace
            .update(cx, |workspace, cx| match outcome {
                Ok(who) => say(workspace, format!("Signed in to GitHub as {}. Push or pull again.", who.login), false, cx),
                Err(error) if cancelled.load(Ordering::SeqCst) => {
                    log::info!("github sign-in: {error:#}");
                    say(workspace, "GitHub sign-in cancelled.", false, cx)
                }
                Err(error) => {
                    log::error!("github sign-in: {error:#}");
                    say(workspace, format!("GitHub sign-in failed: {error:#}"), false, cx)
                }
            })
            .ok();
    })
    .detach();
}

fn sign_out(_: &mut Workspace, cx: &mut Context<Workspace>) {
    let delete = cx.delete_credentials(KEY);
    cx.spawn(async move |workspace, cx| {
        let done = delete.await;
        workspace
            .update(cx, |workspace, cx| match done {
                Ok(()) => say(workspace, "Signed out of GitHub.", false, cx),
                Err(error) => say(workspace, format!("Could not sign out: {error:#}"), false, cx),
            })
            .ok();
    })
    .detach();
}

/// Run git in `dir`. With a token, GitHub is given it as an HTTP header (set through the environment, so it
/// never appears in a command line or in .git/config).
pub fn git(dir: &Path, args: &[&str], token: Option<&str>) -> Result<String> {
    let mut command = std::process::Command::new("git");
    command.current_dir(dir).args(args).env("GIT_TERMINAL_PROMPT", "0").env("GIT_EDITOR", "true");
    if let Some(token) = token {
        command
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "http.https://github.com/.extraheader")
            .env(
                "GIT_CONFIG_VALUE_0",
                format!("AUTHORIZATION: basic {}", base64(format!("x-access-token:{token}").as_bytes())),
            );
    }
    let output = command.output().context("git is not installed, or could not be started")?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        let why = if why.trim().is_empty() { String::from_utf8_lossy(&output.stdout) } else { why };
        bail!("git {}: {}", args.first().copied().unwrap_or(""), why.trim());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Make the folder a repository with a first commit, so it has history from the start.
fn init_and_commit(dir: &Path) -> Result<()> {
    if git(dir, &["rev-parse", "--is-inside-work-tree"], None).is_err() {
        git(dir, &["init"], None)?;
        // `git init -b` needs git 2.28; this works on every version
        git(dir, &["symbolic-ref", "HEAD", "refs/heads/main"], None)?;
    }
    if git(dir, &["rev-parse", "--verify", "HEAD"], None).is_err() {
        git(dir, &["add", "-A"], None)?;
        git(dir, &["commit", "-m", "Initial commit"], None).context(
            "the first commit failed (an empty folder, or git does not know who you are yet: \
             run \"git: set identity\" from the command palette, or sign in to GitHub)",
        )?;
    }
    Ok(())
}

async fn create_and_push(
    client: Arc<dyn HttpClient>,
    token: String,
    dir: PathBuf,
    private: bool,
) -> Result<String> {
    init_and_commit(&dir)?;
    if git(&dir, &["remote", "get-url", "origin"], None).is_ok() {
        bail!("this folder already has a remote called origin; use the git panel to push");
    }
    let name: String = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "project".into())
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let body = serde_json::json!({ "name": name, "private": private }).to_string();
    let request = http_client::Request::builder()
        .method(http_client::Method::POST)
        .uri("https://api.github.com/user/repos")
        .header("Accept", "application/vnd.github+json")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .header("User-Agent", "semi-colon")
        .body(AsyncBody::from(body))?;
    let mut response = client.send(request).await?;
    let mut text = String::new();
    response.body_mut().read_to_string(&mut text).await?;
    let reply: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    if !response.status().is_success() {
        let why = reply["errors"][0]["message"].as_str().or(reply["message"].as_str()).unwrap_or("no reason given");
        bail!("GitHub would not create \"{name}\": {why}");
    }
    let clone_url = reply["clone_url"].as_str().context("GitHub did not return the repository address")?;
    let page = reply["html_url"].as_str().unwrap_or(clone_url).to_string();
    git(&dir, &["remote", "add", "origin", clone_url], None)?;
    git(&dir, &["push", "-u", "origin", "HEAD"], Some(&token))?;
    Ok(page)
}

fn publish(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let folder = workspace
        .project()
        .read(cx)
        .visible_worktrees(cx)
        .find(|worktree| !worktree.read(cx).is_single_file())
        .map(|worktree| worktree.read(cx).abs_path().to_path_buf());
    let Some(dir) = folder else {
        say(workspace, "Open a folder first, then set up version control.", false, cx);
        return;
    };
    let label = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let answer = window.prompt(
        PromptLevel::Info,
        "Set up version control",
        Some(&format!(
            "\"{label}\" is not on GitHub yet. Keep it only on this computer, or also put it on GitHub?"
        )),
        &["Private on GitHub", "Public on GitHub", "Only on this computer", "Cancel"],
        cx,
    );
    let client = cx.http_client();
    let read = cx.read_credentials(KEY);
    cx.spawn_in(window, async move |workspace, cx| {
        let choice = answer.await.ok();
        let Some(choice @ 0..=2) = choice else { return };
        let outcome: Result<String> = async {
            if choice == 2 {
                let dir = dir.clone();
                cx.background_executor().spawn(async move { init_and_commit(&dir) }).await?;
                return Ok("Version control is set up: the folder is a git repository with a first commit.".to_string());
            }
            let token = match read.await {
                Ok(Some((_, token))) => String::from_utf8(token).unwrap_or_default(),
                _ => {
                    workspace.update_in(cx, |_, window, cx| request_sign_in(window, cx))?;
                    bail!("sign in to GitHub first; when it says you are signed in, run github: publish again")
                }
            };
            let page = cx.background_executor().spawn(create_and_push(client, token, dir, choice == 0)).await?;
            workspace.update(cx, |_, cx| cx.open_url(&page))?;
            Ok(format!("Published to {page}"))
        }
        .await;
        workspace
            .update(cx, |workspace, cx| match outcome {
                Ok(message) => say(workspace, message, false, cx),
                Err(error) => {
                    log::error!("github publish: {error:#}");
                    say(workspace, format!("Could not set up version control: {error:#}"), false, cx)
                }
            })
            .ok();
    })
    .detach();
}

// ---------- git actions that need no command line ----------

/// The folder of the open project that git commands run in.
pub fn repo_dir(workspace: &Workspace, cx: &App) -> Option<PathBuf> {
    workspace
        .project()
        .read(cx)
        .visible_worktrees(cx)
        .find(|worktree| !worktree.read(cx).is_single_file())
        .map(|worktree| worktree.read(cx).abs_path().to_path_buf())
}

/// The name and email git uses for new commits, if either is set for any repository on this computer.
pub fn global_identity() -> Option<(String, String)> {
    let name = git(Path::new("."), &["config", "--global", "user.name"], None).ok().filter(|n| !n.is_empty())?;
    let email = git(Path::new("."), &["config", "--global", "user.email"], None).unwrap_or_default();
    Some((name, email))
}

/// The identity git would use in `dir` (the repository's own, else the global one).
pub fn identity(dir: &Path) -> Option<(String, String)> {
    let name = git(dir, &["config", "user.name"], None).ok().filter(|n| !n.is_empty())?;
    let email = git(dir, &["config", "user.email"], None).unwrap_or_default();
    Some((name, email))
}

/// Set the name and email on every commit made from this computer.
pub fn set_identity(name: &str, email: &str) -> Result<()> {
    let here = Path::new(".");
    git(here, &["config", "--global", "user.name", name], None)?;
    git(here, &["config", "--global", "user.email", email], None)?;
    Ok(())
}

/// Read "Your Name <you@example.com>" into its two parts.
pub fn parse_identity(text: &str) -> Option<(String, String)> {
    let (name, rest) = text.split_once('<')?;
    let email = rest.split_once('>')?.0.trim();
    let name = name.trim();
    (!name.is_empty() && email.contains('@')).then(|| (name.to_string(), email.to_string()))
}

/// Branches that can be merged into the current one (local and remote), not the current branch itself.
pub fn mergeable_branches(dir: &Path) -> Result<Vec<String>> {
    let current = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"], None).unwrap_or_default();
    let remotes: Vec<String> = git(dir, &["remote"], None).unwrap_or_default().lines().map(str::to_string).collect();
    let all = git(dir, &["branch", "--all", "--format=%(refname:short)"], None)?;
    Ok(all
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty() && *name != current && !name.ends_with("/HEAD") && !remotes.iter().any(|r| r == name))
        .map(str::to_string)
        .collect())
}

/// If a git command stopped on conflicts, say which files and what to do next; otherwise hand back its own error.
fn stopped_on_conflicts(dir: &Path, what: &str, next: &str, error: anyhow::Error) -> anyhow::Error {
    let conflicts = git(dir, &["diff", "--name-only", "--diff-filter=U"], None).unwrap_or_default();
    if conflicts.is_empty() {
        return error;
    }
    let files: Vec<&str> = conflicts.lines().collect();
    anyhow::anyhow!(
        "{what} stopped on {} file{} with conflicts ({}). Open each one, choose which side to keep, stage it, then {next}",
        files.len(),
        if files.len() == 1 { "" } else { "s" },
        files.join(", ")
    )
}

/// Merge `branch` into the current branch. A merge that stops on conflicts says which files, and what to do next.
pub fn merge(dir: &Path, branch: &str) -> Result<String> {
    git(dir, &["merge", "--no-edit", branch], None).map_err(|error| {
        stopped_on_conflicts(
            dir,
            &format!("merging {branch}"),
            "commit from the git panel. To give up instead, run git: abort merge.",
            error,
        )
    })?;
    Ok(format!("Merged {branch} into the current branch."))
}

/// The latest commits on the current branch, as "abc1234  the message" lines paired with the commit id.
pub fn recent_commits(dir: &Path) -> Result<Vec<(String, String)>> {
    let log = git(dir, &["log", "-n", "50", "--format=%h%x09%s"], None)?;
    Ok(log
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(id, subject)| (id.to_string(), format!("{id}  {subject}")))
        .collect())
}

/// Undo a commit by adding a new commit that reverses it; history is not rewritten.
pub fn revert(dir: &Path, commit: &str) -> Result<String> {
    let parents = git(dir, &["rev-list", "--parents", "-n", "1", commit], None).unwrap_or_default();
    let mut args = vec!["revert", "--no-edit"];
    if parents.split_whitespace().count() > 2 {
        // a merge commit: undo what it brought in, relative to the first parent
        args.extend(["-m", "1"]);
    }
    args.push(commit);
    git(dir, &args, None).map_err(|error| {
        stopped_on_conflicts(
            dir,
            &format!("reverting {commit}"),
            "commit from the git panel. To give up instead, run git: abort revert.",
            error,
        )
    })?;
    Ok(format!("Reverted {commit}: a new commit undoes it."))
}

pub fn abort_revert(dir: &Path) -> Result<()> {
    git(dir, &["revert", "--abort"], None).context("there is no revert in progress to abort")?;
    Ok(())
}

/// Replay the current branch's commits on top of `onto`.
pub fn rebase(dir: &Path, onto: &str) -> Result<String> {
    git(dir, &["rebase", onto], None).map_err(|error| {
        stopped_on_conflicts(
            dir,
            &format!("rebasing onto {onto}"),
            "run git: continue rebase. To give up instead, run git: abort rebase.",
            error,
        )
    })?;
    Ok(format!("Rebased the current branch onto {onto}."))
}

pub fn continue_rebase(dir: &Path) -> Result<String> {
    git(dir, &["rebase", "--continue"], None).map_err(|error| {
        stopped_on_conflicts(
            dir,
            "the rebase",
            "run git: continue rebase again. To give up instead, run git: abort rebase.",
            error,
        )
    })?;
    Ok("The rebase is finished.".to_string())
}

pub fn abort_rebase(dir: &Path) -> Result<()> {
    git(dir, &["rebase", "--abort"], None).context("there is no rebase in progress to abort")?;
    Ok(())
}

pub fn abort_merge(dir: &Path) -> Result<()> {
    git(dir, &["merge", "--abort"], None).context("there is no merge in progress to abort")?;
    Ok(())
}

pub fn tags(dir: &Path) -> Result<Vec<String>> {
    Ok(git(dir, &["tag", "--list", "--sort=-creatordate"], None)?.lines().map(str::to_string).collect())
}

/// Delete a tag here, and on GitHub too when `remote` and the user is signed in.
pub fn delete_tag(dir: &Path, tag: &str, remote: bool, token: Option<&str>) -> Result<String> {
    git(dir, &["tag", "-d", tag], None)?;
    if remote {
        let Some(token) = token else {
            bail!("deleted \"{tag}\" here, but sign in to GitHub (github: sign in) to delete it there too")
        };
        git(dir, &["push", "origin", &format!(":refs/tags/{tag}")], Some(token))?;
        return Ok(format!("Deleted the tag \"{tag}\" here and on GitHub."));
    }
    Ok(format!("Deleted the tag \"{tag}\" from this computer."))
}

/// Clone `url` into a new folder inside `into`, signed in to GitHub when a token is given.
pub fn clone(into: &Path, url: &str, token: Option<&str>) -> Result<()> {
    let github = url.starts_with("https://github.com/");
    git(into, &["clone", "--quiet", url], if github { token } else { None })?;
    Ok(())
}
