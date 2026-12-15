"""A file clicked in the terminal opens in the editor, not as a tab beside the terminals.

Zed opens a clicked path in the last active pane, and a terminal panel pane counts as one.
Here the path goes to a pane of the editor area instead: the active one when it is in the editor
area, otherwise the first."""


def apply(edit, read, write):
    edit(
        "crates/editor/src/items.rs",
        """    let path_to_open = open_target.path();
    let mut opened_items = workspace
        .update_in(cx, |workspace, window, cx| {
            workspace.open_paths(
                vec![path_to_open.path.clone()],
                workspace::OpenOptions {
                    visible: Some(workspace::OpenVisible::OnlyDirectories),
                    ..Default::default()
                },
                None,
                window,
                cx,
            )
        })""",
        """    let path_to_open = open_target.path();
    let mut opened_items = workspace
        .update_in(cx, |workspace, window, cx| {
            // terminal panel panes are not in `panes()`, so a click in the terminal lands in the editor
            let active = workspace.active_pane().clone();
            let editor_pane = if workspace.panes().contains(&active) {
                Some(active)
            } else {
                workspace.panes().first().cloned()
            };
            workspace.open_paths(
                vec![path_to_open.path.clone()],
                workspace::OpenOptions {
                    visible: Some(workspace::OpenVisible::OnlyDirectories),
                    ..Default::default()
                },
                editor_pane.map(|pane| pane.downgrade()),
                window,
                cx,
            )
        })""",
    )
