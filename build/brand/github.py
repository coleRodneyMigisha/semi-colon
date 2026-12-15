"""v0.8.4: sign in to GitHub (github_login crate). git's github.com password prompts are answered from
the keychain; with no sign-in saved, a push or pull starts the sign-in instead of failing quietly."""


def apply(edit, read, write):
    edit("crates/git_ui/Cargo.toml", "git_ui_core.workspace = true\n",
         "git_ui_core.workspace = true\ngithub_login.workspace = true\n")
    edit("crates/zed/src/main.rs", "        app_tour::init(cx);\n", "        app_tour::init(cx);\n        github_login::init(cx);\n")
    edit(
        "crates/git_ui/src/git_panel.rs",
        """            move |prompt, tx, cancellation, cx| {
                window
                    .update(cx, |_, window, cx| {
                        workspace.update(cx, |workspace, cx| {
                            workspace.toggle_modal(window, cx, |window, cx| {
                                AskPassModal::new(
                                    operation.clone(),
                                    prompt.into(),
                                    tx,
                                    cancellation,
                                    window,
                                    cx,
                                )
                            });
                        })
                    })
                    .ok();
            },""",
        """            move |prompt, tx, cancellation, cx| {
                let workspace = workspace.clone();
                let operation = operation.clone();
                let asked = prompt.clone();
                github_login::answer(
                    asked,
                    tx,
                    cx,
                    move |tx, cx| {
                        window
                            .update(cx, |_, window, cx| {
                                workspace.update(cx, |workspace, cx| {
                                    workspace.toggle_modal(window, cx, |window, cx| {
                                        AskPassModal::new(
                                            operation.clone(),
                                            prompt.into(),
                                            tx,
                                            cancellation,
                                            window,
                                            cx,
                                        )
                                    });
                                })
                            })
                            .ok();
                    },
                    move |cx| {
                        window
                            .update(cx, |_, window, cx| github_login::request_sign_in(window, cx))
                            .ok();
                    },
                );
            },""",
    )
