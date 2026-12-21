"""v0.9.0: `semi-colon update [--apply]` on the command line, a sign-in dialog that shows the GitHub code,
and the git actions Zed leaves to the command line (merge, revert, rebase, delete tag, set identity, clone private
repositories) in the git panel's menu. Called by apply.py with its edit helpers."""
from pathlib import Path

HERE = Path(__file__).parent
CLI = "crates/cli/src/main.rs"
PANEL = "crates/git_ui/src/git_panel.rs"


def apply(edit, read, write):
    # ---------- semi-colon update ----------
    write("crates/cli/src/update.rs", (HERE / "cli_update.rs").read_text())
    write("crates/cli/src/version.txt", (HERE / "VERSION").read_text().strip() + "\n")
    edit(CLI, "mod completions;\n", "mod completions;\nmod update;\n")
    edit(CLI, "    let args = Args::parse();\n",
         "    // `semi-colon update [--apply]` never starts the editor\n"
         "    {\n"
         "        let raw: Vec<String> = std::env::args().collect();\n"
         "        if update::is_update_command(&raw) {\n"
         "            return update::run(&raw);\n"
         "        }\n"
         "    }\n\n"
         "    let args = Args::parse();\n")
    edit(CLI, "          Open file/folder in a new window\",\n",
         "          Open file/folder in a new window\n"
         "    `zed update`\n"
         "          Check for a newer version\n"
         "    `zed update --apply`\n"
         "          Install the newer version\",\n")

    # ---------- git without the command line ----------
    write("crates/git_ui/src/semi_colon_git.rs", (HERE / "semi_colon_git.rs").read_text())
    edit("crates/git_ui/src/git_ui.rs", "pub mod picker_prompt;\n", "pub mod picker_prompt;\nmod semi_colon_git;\n")
    edit("crates/git_ui/src/git_ui.rs", "    git_graph::init(cx);\n", "    git_graph::init(cx);\n    semi_colon_git::init(cx);\n")
    edit(PANEL,
         '            .action("View Stash", zed_actions::git::ViewStash.boxed_clone())\n',
         '            .action("View Stash", zed_actions::git::ViewStash.boxed_clone())\n'
         '            .separator()\n'
         '            .action("Merge Branch…", github_login::MergeBranch.boxed_clone())\n'
         '            .action("Abort Merge", github_login::AbortMerge.boxed_clone())\n'
         '            .action("Undo a Commit (Revert)…", github_login::RevertCommit.boxed_clone())\n'
         '            .action("Abort Revert", github_login::AbortRevert.boxed_clone())\n'
         '            .action("Rebase onto Branch…", github_login::RebaseBranch.boxed_clone())\n'
         '            .action("Continue Rebase", github_login::ContinueRebase.boxed_clone())\n'
         '            .action("Abort Rebase", github_login::AbortRebase.boxed_clone())\n'
         '            .action("Delete Tag…", github_login::DeleteTag.boxed_clone())\n'
         '            .separator()\n'
         '            .action("Set Name and Email for Commits…", github_login::SetIdentity.boxed_clone())\n'
         '            .action("Sign in to GitHub…", github_login::SignIn.boxed_clone())\n'
         '            .action("Sign out of GitHub", github_login::SignOut.boxed_clone())\n')
    # cloning a private GitHub repository uses the saved sign-in
    edit("crates/git_ui/src/clone.rs",
         """                    let fs = workspace.app_state().fs.clone();
                    let destination_dir = destination_dir.clone();
                    let repo_url = repo_url.clone();
                    cx.spawn(async move |_workspace, _cx| {
                        fs.git_clone(destination_dir.as_path(), &repo_url).await
                    })""",
         """                    let destination_dir = destination_dir.clone();
                    let repo_url = repo_url.clone();
                    let token = github_login::saved_token(cx);
                    cx.spawn(async move |_workspace, cx| {
                        let token = token.await;
                        cx.background_executor()
                            .spawn(async move {
                                github_login::clone(destination_dir.as_path(), &repo_url, token.as_deref())
                            })
                            .await
                    })""")
