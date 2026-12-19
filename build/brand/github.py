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

    # v0.8.5: a push with nowhere to push to offers to set up version control, instead of a toast that says no
    edit(
        "crates/git_ui/src/git_panel.rs",
        """                Ok(None) => {
                    this.update(cx, |this, cx| {
                        this.show_error_toast(
                            "push",
                            anyhow::anyhow!("No remote available to push to. Add a remote to be able to publish changes."),
                            cx,
                        )
                    })
                    .ok();
                    return Ok(());
                }""",
        """                Ok(None) => {
                    cx.update(|window, cx| github_login::request_publish(window, cx)).ok();
                    return Ok(());
                }""",
    )
    # a folder with no repository gets a second button next to Initialize Repository
    edit(
        "crates/git_ui/src/git_panel.rs",
        """                                    cx.dispatch_action(&git::Init);
                                })
                            }),
                    )
""",
        """                                    cx.dispatch_action(&git::Init);
                                })
                            }),
                    )
                    .child(
                        Button::new("publish_repository", "Set up and publish…")
                            .label_size(LabelSize::Small)
                            .style(ButtonStyle::Outlined)
                            .tooltip(Tooltip::text("git init + first commit, on this computer or on GitHub"))
                            .on_click(|_, window, cx| github_login::request_publish(window, cx)),
                    )
""",
    )
