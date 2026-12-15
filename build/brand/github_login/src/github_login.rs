//! Sign in to GitHub from the editor, so pushing, pulling and fetching over HTTPS just work.
//!
//! "github: sign in" (command palette) runs GitHub's device flow: the editor shows a one-time code,
//! opens github.com/login/device, the user approves, and the token goes in the system keychain.
//! git's askpass prompts for github.com are then answered from the keychain; with no token saved,
//! the push or pull starts the sign-in instead of failing quietly.

use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use askpass::EncryptedPassword;
use futures::{AsyncReadExt as _, channel::oneshot};
use gpui::{Action as _, App, AsyncApp, ClipboardItem, Context, Window, actions};
use http_client::{AsyncBody, HttpClient};
use serde::Deserialize;
use std::sync::Arc;
use workspace::{Toast, Workspace, notifications::NotificationId};

actions!(github, [SignIn, SignOut]);

/// The public Client ID of the semi-colon OAuth App (device flow enabled). It is not a secret.
const CLIENT_ID: &str = "Ov23liyWb2rBjGzWquvs";
const KEY: &str = "https://github.com/semi-colon-sign-in";
const SCOPE: &str = "repo";

struct SignInToast;

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &SignIn, _, cx| sign_in(workspace, cx));
        workspace.register_action(|workspace, _: &SignOut, _, cx| sign_out(workspace, cx));
    })
    .detach();
}

/// Start the sign-in from code that has a window but no workspace in hand.
pub fn request_sign_in(window: &mut Window, cx: &mut App) {
    window.dispatch_action(SignIn.boxed_clone(), cx);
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

async fn login_name(client: &Arc<dyn HttpClient>, token: &str) -> Result<String> {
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
    value["login"].as_str().map(str::to_string).context("GitHub did not say who you are")
}

fn say(workspace: &mut Workspace, message: impl Into<String>, keep: bool, cx: &mut Context<Workspace>) {
    let toast = Toast::new(NotificationId::unique::<SignInToast>(), message.into());
    workspace.show_toast(if keep { toast } else { toast.autohide() }, cx);
}

fn sign_in(_: &mut Workspace, cx: &mut Context<Workspace>) {
    let client = cx.http_client();
    cx.spawn(async move |workspace, cx| {
        let outcome: Result<String> = async {
            let text = post_form(
                &client,
                "https://github.com/login/device/code",
                format!("client_id={CLIENT_ID}&scope={SCOPE}"),
            )
            .await
            .context("GitHub would not start a sign-in (is Device Flow enabled on the OAuth App?)")?;
            let code: DeviceCode = serde_json::from_str(&text).context("reading GitHub's reply")?;
            let shown = code.clone_for_toast();
            workspace.update(cx, |workspace, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(shown.0.clone()));
                cx.open_url(&shown.1);
                say(
                    workspace,
                    format!(
                        "GitHub sign-in: enter the code {} at {} (the code is copied; this window keeps waiting).",
                        shown.0, shown.1
                    ),
                    true,
                    cx,
                );
            })?;

            let mut interval = code.interval.max(5);
            let mut waited = 0;
            let token = loop {
                cx.background_executor().timer(Duration::from_secs(interval)).await;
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

            let login = login_name(&client, &token).await.unwrap_or_else(|_| "x-access-token".to_string());
            let write = cx.update(|cx| cx.write_credentials(KEY, &login, token.as_bytes()));
            write.await.context("no system keychain to keep the sign-in in")?;
            Ok(login)
        }
        .await;

        workspace
            .update(cx, |workspace, cx| match outcome {
                Ok(login) => say(workspace, format!("Signed in to GitHub as {login}. Push or pull again."), false, cx),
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

impl DeviceCode {
    fn clone_for_toast(&self) -> (String, String) {
        (self.user_code.clone(), self.verification_uri.clone())
    }
}
