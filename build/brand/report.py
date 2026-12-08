"""Problem reporting through GitHub issues the user reads and submits; nothing is sent to Zed.
Called by apply.py with its edit helpers."""
from pathlib import Path

REPO = "https://github.com/coleRodneyMigisha/semi-colon"
FEEDBACK = "crates/feedback/src/feedback.rs"
TELEMETRY = "crates/client/src/telemetry.rs"


def apply(edit, read, write):
    version = (Path(__file__).parent / "VERSION").read_text().strip()
    no_telemetry(edit, read, write)
    issues(edit, read, write, version)


def between(read, write, path, start, end, new):
    text = read(path)
    assert text.count(start) == 1, f"{path}: {start!r} found {text.count(start)} times"
    a = text.index(start)
    b = text.index(end, a)
    write(path, text[:a] + new + text[b:])


def no_telemetry(edit, read, write):
    edit(TELEMETRY, "    fn report_event(self: &Arc<Self>, mut event: Event) {\n",
         "    fn report_event(self: &Arc<Self>, mut event: Event) {\n"
         "        // semi-colon collects no usage data\n"
         "        if true {\n            return;\n        }\n")
    # record crashes locally so they can be offered as an issue; nothing is uploaded
    between(read, write, TELEMETRY, "pub fn should_install_crash_handler(", "static DOTNET_PROJECT_FILES_REGEX",
            "pub fn should_install_crash_handler(_channel: ReleaseChannel) -> bool {\n    true\n}\n\n")
    edit("crates/zed/src/reliability.rs",
         "    if client.telemetry().diagnostics_enabled() {\n        let client = client.clone();\n"
         "        cx.background_spawn(async move {\n            upload_previous_minidumps",
         "    if false {\n        let client = client.clone();\n"
         "        cx.background_spawn(async move {\n            upload_previous_minidumps")

    edit("crates/onboarding/src/basics_page.rs", "        .child(render_telemetry_section(&mut tab_index, cx))\n", "")

    page = "crates/settings_ui/src/page_data.rs"
    edit(page, "    fn privacy_section() -> [SettingsPageItem; 4] {\n", "    fn privacy_section() -> [SettingsPageItem; 2] {\n")
    between(read, write, page,
            '            SettingsPageItem::SettingItem(SettingItem {\n                title: "Telemetry Diagnostics",',
            '            SettingsPageItem::SettingItem(SettingItem {\n                title: "Anthropic Data Retention",', "")


def issues(edit, read, write, version):
    between(read, write, FEEDBACK, "const ZED_REPO_URL:", "pub fn init(cx: &mut App) {\n",
            HELPERS.replace("@REPO@", REPO).replace("@VERSION@", version))
    edit(FEEDBACK,
         "    cx.observe_new(|workspace: &mut Workspace, _, _| {\n        workspace\n",
         "    cx.observe_new(|workspace: &mut Workspace, window, cx| {\n"
         "        static ASKED: AtomicBool = AtomicBool::new(false);\n"
         "        if let Some(window) = window\n"
         "            && !ASKED.swap(true, Ordering::SeqCst)\n"
         "        {\n"
         "            offer_crash_report(window, cx);\n"
         "        }\n"
         "        workspace\n")
    edit(FEEDBACK, "use client::telemetry;\n",
         "use std::sync::atomic::{AtomicBool, Ordering};\n\nuse client::telemetry;\nuse gpui::{Context, Window};\n")

    cargo = "crates/feedback/Cargo.toml"
    edit(cargo, "[dependencies]\n", "[dependencies]\npaths.workspace = true\nserde_json.workspace = true\n")

    menus = "crates/zed/src/zed/app_menus.rs"
    edit(menus, '"File Bug Report..."', '"Report a Problem..."')
    between(read, write, menus, '                MenuItem::action("Email Us..."', "\n", "")
    edit(menus, '"Zed Repository"', '"semi-colon on GitHub"')


HELPERS = '''const ZED_REPO_URL: &str = "@REPO@";

const REQUEST_FEATURE_URL: &str = "@REPO@/issues/new?labels=enhancement";

fn issue_url(title: &str, body: &str) -> String {
    format!(
        "@REPO@/issues/new?title={}&body={}",
        urlencoding::encode(title),
        urlencoding::encode(body)
    )
}

fn file_bug_report_url(specs: &SystemSpecs) -> String {
    issue_url(
        "",
        &format!(
            "**What happened?**\\n\\n\\n**What did you expect?**\\n\\n\\n---\\nsemi-colon @VERSION@\\n{specs}"
        ),
    )
}

fn email_zed_url(specs: &SystemSpecs) -> String {
    file_bug_report_url(specs)
}

/// The last crash recorded on this machine, as an issue title and body.
fn last_crash() -> Option<(String, String)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(paths::logs_dir()).ok()?.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let Some(info) = std::fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice::<serde_json::Value>(&data).ok())
            .filter(|info| info.get("minidump_error").is_some())
        else {
            continue;
        };
        let modified = entry.metadata().and_then(|data| data.modified()).ok();
        found.push((modified, info));
        // each crash is offered once
        std::fs::remove_file(path.with_extension("dmp")).ok();
        std::fs::remove_file(path).ok();
    }
    let (_, info) = found.into_iter().max_by_key(|(modified, _)| *modified)?;

    let message = info["panic"]["message"]
        .as_str()
        .or_else(|| info["abort_message"].as_str())
        .unwrap_or("the editor stopped without an error message");
    let location = info["panic"]["span"].as_str().unwrap_or("unknown");
    let home = paths::home_dir().to_string_lossy().into_owned();
    let message: String = message.replace(&home, "~").chars().take(2000).collect();
    let title: String = message.lines().next().unwrap_or("").chars().take(80).collect();
    let body = format!(
        "**What were you doing?**\\n\\n\\n---\\nsemi-colon @VERSION@, {} {}\\nWhere: `{location}`\\n\\n```\\n{message}\\n```",
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    Some((format!("Crash: {title}"), body))
}

fn offer_crash_report(window: &mut Window, cx: &mut Context<Workspace>) {
    let Some((title, body)) = last_crash() else {
        return;
    };
    let answer = window.prompt(
        PromptLevel::Info,
        "semi-colon closed unexpectedly last time",
        Some("Report it as a GitHub issue? Your browser opens with the details, and nothing is sent until you submit it there."),
        &["Report", "Not now"],
        cx,
    );
    cx.spawn(async move |_, cx| {
        if answer.await.ok() == Some(0) {
            cx.update(|cx| cx.open_url(&issue_url(&title, &body)));
        }
    })
    .detach();
}

'''
