"""The notebook editor: switch on Zed's unfinished one and fix what would damage files.
Called by apply.py with its edit helpers."""

CELL = "crates/repl/src/notebook/cell.rs"
UI = "crates/repl/src/notebook/notebook_ui.rs"


def apply(edit, read, write):
    enable(edit)
    lossless_save(edit)
    right_kernel(edit)

    def between(path, start, end, new):
        """Replace everything from `start` up to (not including) `end`."""
        text = read(path)
        assert text.count(start) == 1, f"{path}: {start!r} found {text.count(start)} times"
        a = text.index(start)
        b = text.index(end, a)
        write(path, text[:a] + new + text[b:])

    look(edit, between)
    offer_install(edit)
    ask_trust_first(edit)


def ask_trust_first(edit):
    """Starting a kernel runs code from the notebook's folder (its virtual environment, or a module
    there that shadows ipykernel), and opening a notebook starts one. So wait until the folder is
    trusted (Zed's restricted mode), as language servers do."""
    edit(UI, "use project::{Project, ProjectEntryId, ProjectPath};\n",
         "use project::{\n    Project, ProjectEntryId, ProjectPath,\n"
         "    trusted_worktrees::{TrustedWorktrees, TrustedWorktreesEvent},\n};\n")
    edit(UI, "    offer: Option<KernelOffer>,\n}\n",
         "    offer: Option<KernelOffer>,\n    waiting_for_trust: bool,\n}\n")
    edit(UI, "            offer: None,\n        };\n",
         "            offer: None,\n            waiting_for_trust: false,\n        };\n"
         "        if let Some(trusted_worktrees) = TrustedWorktrees::try_get_global(cx) {\n"
         "            cx.subscribe_in(&trusted_worktrees, window, |this: &mut Self, _, event, window, cx| {\n"
         "                if matches!(event, TrustedWorktreesEvent::Trusted(..))\n"
         "                    && this.waiting_for_trust\n"
         "                    && this.trusted(cx)\n"
         "                {\n"
         "                    this.waiting_for_trust = false;\n"
         "                    this.refresh_kernelspecs(cx);\n"
         "                    this.launch_kernel(window, cx);\n"
         "                    cx.notify();\n"
         "                }\n"
         "            })\n"
         "            .detach();\n"
         "        }\n")
    # looking for kernels runs the project's Python
    edit(UI, "    fn refresh_kernelspecs(&mut self, cx: &mut Context<Self>) {\n",
         "    fn trusted(&self, cx: &mut Context<Self>) -> bool {\n"
         "        let Some(trusted_worktrees) = TrustedWorktrees::try_get_global(cx) else {\n"
         "            return true;\n"
         "        };\n"
         "        let worktree_store = self.project.read(cx).worktree_store();\n"
         "        let worktree_id = self.worktree_id;\n"
         "        trusted_worktrees.update(cx, |trusted, cx| trusted.can_trust(&worktree_store, worktree_id, cx))\n"
         "    }\n\n"
         "    fn refresh_kernelspecs(&mut self, cx: &mut Context<Self>) {\n"
         "        if !self.trusted(cx) {\n            return;\n        }\n")
    edit(UI, "    fn launch_kernel(&mut self, window: &mut Window, cx: &mut Context<Self>) {\n",
         "    fn launch_kernel(&mut self, window: &mut Window, cx: &mut Context<Self>) {\n"
         "        if !self.trusted(cx) {\n            self.waiting_for_trust = true;\n            return;\n        }\n")
    # every other way to a kernel (the picker, restart) ends here
    edit(UI, "        let entity_id = cx.entity_id();\n        let working_directory = self\n",
         "        if !self.trusted(cx) {\n"
         "            self.waiting_for_trust = true;\n"
         "            self.kernel = Kernel::Shutdown;\n"
         "            cx.notify();\n"
         "            return;\n"
         "        }\n"
         "        self.waiting_for_trust = false;\n"
         "        let entity_id = cx.entity_id();\n        let working_directory = self\n")
    # as with a missing kernel, running must not wipe the cell's saved output
    edit(UI, "        if self.offer.is_some() {\n            return;\n        }\n",
         "        if self.offer.is_some() || self.waiting_for_trust {\n            return;\n        }\n")
    edit(UI, "        let offer = self.offer.as_ref()?;\n",
         "        if self.waiting_for_trust {\n"
         "            return Some(\n"
         "                h_flex()\n"
         "                    .w_full()\n"
         "                    .flex_none()\n"
         "                    .px_3()\n"
         "                    .py_1()\n"
         "                    .gap_3()\n"
         "                    .border_b_1()\n"
         "                    .border_color(cx.theme().colors().border)\n"
         "                    .bg(cx.theme().colors().elevated_surface_background)\n"
         "                    .child(\n"
         "                        Label::new(\"Running cells runs code from this folder, which is not trusted yet.\")\n"
         "                            .size(LabelSize::Small),\n"
         "                    )\n"
         "                    .child(div().flex_1())\n"
         "                    .child(\n"
         "                        Button::new(\"kernel-trust\", \"Trust…\")\n"
         "                            .label_size(LabelSize::Small)\n"
         "                            .color(Color::Accent)\n"
         "                            .on_click(|_, window, cx| {\n"
         "                                window.dispatch_action(Box::new(workspace::ToggleWorktreeSecurity), cx)\n"
         "                            }),\n"
         "                    ),\n"
         "            );\n"
         "        }\n"
         "        let offer = self.offer.as_ref()?;\n")


def enable(edit):
    text_from = (
        '    if cx.has_flag::<NotebookFeatureFlag>() || std::env::var("LOCAL_NOTEBOOK_DEV").is_ok() {\n'
        "        workspace::register_project_item::<NotebookEditor>(cx);\n"
        "    }\n\n"
        "    cx.observe_flag::<NotebookFeatureFlag, _>({\n"
        "        move |flag, cx| {\n"
        "            if *flag {\n"
        "                workspace::register_project_item::<NotebookEditor>(cx);\n"
        "            } else {\n"
        "                // todo: there is no way to unregister a project item, so if the feature flag\n"
        "                // gets turned off they need to restart Zed.\n"
        "            }\n"
        "        }\n"
        "    })\n"
        "    .detach();\n"
    )
    edit(UI, text_from, "    workspace::register_project_item::<NotebookEditor>(cx);\n")
    edit(UI, "use feature_flags::{FeatureFlagAppExt as _, NotebookFeatureFlag};\n", "")


def lossless_save(edit):
    """Keep each output exactly as the file or kernel gave it, instead of rebuilding it from the
    screen (which dropped tables, images and Markdown). Keep sources byte for byte."""
    edit(CELL, 'source.lines().map(|l| format!("{}\\n", l)).collect();\n\n        let outputs',
         "source.split_inclusive('\\n').map(String::from).collect();\n\n        let outputs")
    edit(CELL, 'source.lines().map(|l| format!("{}\\n", l)).collect();\n\n        nbformat::v4::Cell::Markdown',
         "source.split_inclusive('\\n').map(String::from).collect();\n\n        nbformat::v4::Cell::Markdown")
    edit(CELL, 'self.source.lines().map(|l| format!("{}\\n", l)).collect();',
         "self.source.split_inclusive('\\n').map(String::from).collect();")

    # the buffer already holds the source; setting it again marked every opened notebook modified
    edit(CELL, "            editor.set_text(source.clone(), window, cx);\n", "")

    edit(CELL, "                let outputs = convert_outputs(outputs, window, cx);\n",
         "                let saved_outputs = outputs.clone();\n"
         "                let outputs = convert_outputs(outputs, window, cx);\n")
    edit(CELL, "                            outputs,\n                        },\n",
         "                            outputs,\n                            saved_outputs,\n                        },\n")
    edit(CELL, "        outputs: Vec<Output>,\n    },\n}\n",
         "        outputs: Vec<Output>,\n        saved_outputs: Vec<nbformat::v4::Output>,\n    },\n}\n")
    edit(CELL, "    fn into_outputs(self) -> (Option<i32>, Vec<Output>) {\n",
         "    fn into_outputs(self) -> (Option<i32>, Vec<Output>, Vec<nbformat::v4::Output>) {\n")
    edit(CELL, "                outputs,\n            } => (execution_count, outputs),\n",
         "                outputs,\n                saved_outputs,\n"
         "            } => (execution_count, outputs, saved_outputs),\n")
    edit(CELL, "        let (execution_count, outputs) = cell_source.into_outputs();\n",
         "        let (execution_count, outputs, saved_outputs) = cell_source.into_outputs();\n")
    edit(CELL, "            outputs,\n            selected: false,\n",
         "            outputs,\n            saved_outputs,\n            outputs_changed: false,\n"
         "            selected: false,\n")
    edit(CELL, "    outputs: Vec<Output>,\n    selected: bool,\n",
         "    outputs: Vec<Output>,\n    saved_outputs: Vec<nbformat::v4::Output>,\n"
         "    pub(super) outputs_changed: bool,\n    selected: bool,\n")

    edit(CELL,
         "        self.editor.read(cx).buffer().read(cx).is_dirty(cx)\n    }\n\n"
         "    pub fn to_nbformat_cell(&self, cx: &App) -> nbformat::v4::Cell {\n"
         "        let source = self.current_source(cx);\n"
         "        let source_lines: Vec<String> = source.split_inclusive('\\n').map(String::from).collect();\n\n"
         "        let outputs",
         "        self.outputs_changed || self.editor.read(cx).buffer().read(cx).is_dirty(cx)\n    }\n\n"
         "    pub fn to_nbformat_cell(&self, cx: &App) -> nbformat::v4::Cell {\n"
         "        let source = self.current_source(cx);\n"
         "        let source_lines: Vec<String> = source.split_inclusive('\\n').map(String::from).collect();\n\n"
         "        let outputs")
    edit(CELL, "        let outputs = self.outputs_to_nbformat(cx);\n",
         "        let outputs = self.saved_outputs.clone();\n")
    edit(CELL,
         "    fn outputs_to_nbformat(&self, cx: &App) -> Vec<nbformat::v4::Output> {\n"
         "        self.outputs\n"
         "            .iter()\n"
         "            .filter_map(|output| output.to_nbformat(cx))\n"
         "            .collect()\n"
         "    }\n",
         RECORD)
    edit(CELL, "        self.outputs.clear();\n        self.execution_duration = None;\n",
         "        self.outputs_changed |= !self.saved_outputs.is_empty();\n"
         "        self.saved_outputs.clear();\n"
         "        self.outputs.clear();\n        self.execution_duration = None;\n")
    edit(CELL, "        match &message.content {\n            JupyterMessageContent::StreamContent(stream) => {\n",
         "        self.record_output(&message.content);\n"
         "        match &message.content {\n            JupyterMessageContent::StreamContent(stream) => {\n")

    edit(UI, "                    code_cell.update(cx, |code_cell, cx| {\n"
             "                        let editor = code_cell.editor();\n",
         "                    code_cell.update(cx, |code_cell, cx| {\n"
         "                        code_cell.outputs_changed = false;\n"
         "                        let editor = code_cell.editor();\n")


RECORD = """    fn record_output(&mut self, content: &JupyterMessageContent) {
        let (kind, value) = match content {
            JupyterMessageContent::StreamContent(c) => ("stream", serde_json::to_value(c)),
            JupyterMessageContent::DisplayData(c) => ("display_data", serde_json::to_value(c)),
            JupyterMessageContent::ExecuteResult(c) => ("execute_result", serde_json::to_value(c)),
            JupyterMessageContent::ErrorOutput(c) => ("error", serde_json::to_value(c)),
            _ => return,
        };
        let output = value.and_then(|mut value| {
            if let Some(object) = value.as_object_mut() {
                object.remove("transient");
                object.insert("output_type".into(), kind.into());
            }
            serde_json::from_value::<nbformat::v4::Output>(value)
        });
        let Some(output) = output.log_err() else {
            return;
        };
        self.outputs_changed = true;
        // Jupyter stores one run of a stream as a single output
        if let (
            Some(nbformat::v4::Output::Stream { name: last, text: all }),
            nbformat::v4::Output::Stream { name, text },
        ) = (self.saved_outputs.last_mut(), &output)
            && last == name
        {
            all.0.push_str(&text.0);
            return;
        }
        self.saved_outputs.push(output);
    }
"""


def right_kernel(edit):
    """Run a notebook with the kernel it names (an R notebook was run with Python)."""
    edit(UI,
         "        let spec = self.kernel_specification.clone().or_else(|| {\n"
         "            ReplStore::global(cx)\n"
         "                .read(cx)\n"
         "                .active_kernelspec(self.worktree_id, None, cx)\n"
         "        });\n\n"
         "        let spec = spec.unwrap_or_else(|| {\n"
         "            KernelSpecification::Jupyter(LocalKernelSpecification {\n",
         FIND_START)
    edit(UI,
         "                    env: None,\n"
         "                },\n"
         "            })\n"
         "        });\n\n"
         "        self.launch_kernel_with_spec(spec, window, cx);\n"
         "    }\n\n"
         "    fn launch_kernel_with_spec(\n",
         "                    env: None,\n"
         "                },\n"
         "            })\n"
         "        })\n"
         "    }\n\n"
         "    fn launch_kernel_with_spec(\n")
    # the file's own kernel name stays unless the user picks another kernel
    edit(UI, "            if let Ok(k) = serde_json::from_value(kernelspec_json) {\n",
         "            if item.notebook.metadata.kernelspec.is_none()\n"
         "                && let Ok(k) = serde_json::from_value(kernelspec_json)\n"
         "            {\n")
    edit(UI, "        self.execution_requests.clear();\n\n        self.launch_kernel_with_spec(spec, window, cx);\n",
         "        self.execution_requests.clear();\n"
         "        self.notebook_item\n"
         "            .update(cx, |item, _| item.notebook.metadata.kernelspec = None);\n\n"
         "        self.launch_kernel_with_spec(spec, window, cx);\n")


FIND_START = """        if let Some(spec) = self.kernel_specification.clone() {
            return self.launch_kernel_with_spec(spec, window, cx);
        }
        let (wanted, language) = {
            let metadata = &self.notebook_item.read(cx).notebook.metadata;
            let kernelspec = metadata.kernelspec.as_ref();
            let language = kernelspec
                .and_then(|spec| spec.language.clone())
                .or_else(|| metadata.language_info.as_ref().map(|info| info.name.clone()))
                .unwrap_or_else(|| "python".to_string());
            (kernelspec.map(|spec| spec.name.clone()), language.to_lowercase())
        };
        let project = self.project.clone();
        let worktree_id = self.worktree_id;
        let (jupyter, python) = ReplStore::global(cx).update(cx, |store, cx| {
            (
                store.refresh_kernelspecs(cx),
                store.refresh_python_kernelspecs(worktree_id, &project, cx),
            )
        });
        self.kernel = Kernel::StartingKernel(gpui::Task::ready(()).shared());
        cx.spawn_in(window, async move |this, cx| {
            util::ResultExt::log_err(jupyter.await);
            util::ResultExt::log_err(python.await);
            this.update_in(cx, |this, window, cx| {
                // the user may have picked a kernel while we were looking
                if this.kernel_specification.is_some() {
                    return;
                }
                match this.missing_package(wanted.clone(), &language, cx) {
                    Some(offer) => {
                        this.kernel = Kernel::Shutdown;
                        this.offer = Some(offer);
                        cx.notify();
                    }
                    None => this.launch_found(wanted, &language, window, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    fn find_kernel(
        &self,
        wanted: Option<&str>,
        language: &str,
        cx: &App,
    ) -> Option<KernelSpecification> {
        let store = ReplStore::global(cx).read(cx);
        let usable = |spec: &&KernelSpecification| {
            spec.has_ipykernel() && spec.language().to_lowercase() == language
        };
        let specs = || {
            store
                .kernel_specifications_for_worktree(self.worktree_id)
                .filter(usable)
        };
        let named = specs().find(|spec| Some(spec.name().as_ref()) == wanted);
        let project_env = || {
            specs()
                .find(|spec| store.is_recommended_kernel(self.worktree_id, spec))
                .or_else(|| specs().find(|spec| matches!(spec, KernelSpecification::PythonEnv(_))))
        };
        let found = store
            .selected_kernel(self.worktree_id)
            .filter(usable)
            // a name other than the generic "python3" is a deliberate choice
            .or_else(|| named.filter(|_| wanted != Some("python3")))
            .or_else(project_env)
            .or(named)
            .or_else(|| specs().next())
            .cloned();
        if found.is_some() || language != "python" {
            return found;
        }
        if private_env().join("ready").is_file() {
            return Some(private_kernel());
        }
        Some({
            KernelSpecification::Jupyter(LocalKernelSpecification {
"""


def look(edit, between):
    """The notebook as in the approved motion preview: a top bar, a run gutter, raised source
    blocks with a left line, a moving line while a cell runs, and output that fades in."""
    between(UI, "    fn button_group(", "    fn cell_list(", TOOLBAR)
    between(UI, "            .child(\n                h_flex()\n                    .flex_1()\n                    .w_full()\n"
                "                    .h_full()\n                    .gap_2()\n",
            "impl Focusable for NotebookEditor {", LAYOUT)
    edit(UI, "pub(crate) const GUTTER_WIDTH: f32 = 19.0;", "pub(crate) const GUTTER_WIDTH: f32 = 52.0;")

    # text cells: no rail, only a short accent line when selected
    between(CELL, "    fn gutter(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {\n"
                  "        let is_selected = self.selected();\n\n        div()",
            "    fn cell_position(&self) -> Option<&CellPosition>;", PLAIN_GUTTER)
    between(CELL, "    pub fn gutter_output(", "impl RenderableCell for CodeCell {", OUTPUT_GUTTER)
    between(CELL, "    fn gutter(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {\n"
                  "        let is_selected = self.selected();\n        let execution_count",
            "impl RunnableCell for CodeCell {", CODE_GUTTER)
    edit(CELL, "        if self.selected() {\n            let mut color = cx.theme().colors().element_hover;\n"
               "            color.fade_out(0.5);\n            color\n        } else {\n"
               "            // Not sure if this is correct, previous was TODO: this is wrong\n"
               "            gpui::transparent_black()\n        }\n",
         "        gpui::transparent_black()\n")

    between(CELL, "                        div().py_1p5().w_full().child(\n                            div()\n"
                  "                                .relative()\n",
            "            .when(\n                self.has_outputs() || self.execution_duration", SOURCE)
    edit(CELL, "                                    v_flex()\n                                        .size_full()\n"
               "                                        .flex_1()\n                                        .py_3()\n"
               "                                        .px_5()\n                                        .rounded_lg()\n"
               "                                        .border_1()\n",
         "                                    v_flex()\n                                        .size_full()\n"
         "                                        .flex_1()\n                                        .px_3p5()\n")
    edit(CELL, "                                                .children(self.outputs.iter().map(|output| {\n"
               "                                                    div().children(output.content(window, cx))\n"
               "                                                })),\n",
         "                                                .children(self.outputs.iter().map(|output| {\n"
         "                                                    div().children(output.content(window, cx))\n"
         "                                                }))\n"
         "                                                .with_animation(\n"
         "                                                    (\"output-in\", self.execution_count.unwrap_or(0) as usize),\n"
         "                                                    gpui::Animation::new(Duration::from_millis(180))\n"
         "                                                        .with_easing(gpui::ease_out_quint()),\n"
         "                                                    |output, t| output.opacity(t),\n"
         "                                                ),\n")
    # plots with a transparent background (R) were black on black
    edit("crates/repl/src/outputs/image.rs", "        img(image).w(width).h(height)\n",
         "        div().w(width).h(height).bg(gpui::white()).child(img(image).size_full())\n")
    edit(CELL, "use util::ResultExt;\n", "use util::ResultExt;\nuse gpui::AnimationExt as _;\n")
    # the language badge is gone; drop the lookup that fed it
    between(CELL, "        // get the language from the editor's buffer\n", "        v_flex()\n", "")


TOOLBAR = '''    fn render_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let status = self.kernel.status();
        let dot = match &status {
            KernelStatus::Idle => Color::Success,
            KernelStatus::Busy | KernelStatus::Restarting => Color::Warning,
            KernelStatus::Error => Color::Error,
            _ => Color::Muted,
        };
        let busy = matches!(status, KernelStatus::Busy);
        let name = match &self.kernel_specification {
            Some(KernelSpecification::Jupyter(spec)) => spec.kernelspec.display_name.clone(),
            Some(spec) => spec.name().to_string(),
            None => "Select kernel".to_string(),
        };
        let view = cx.entity().downgrade();
        let text = |id: &'static str, label: &'static str, color: Color| {
            Button::new(id, label).label_size(LabelSize::Small).color(color)
        };
        let icon = |id: &'static str, icon: IconName| {
            IconButton::new(id, icon)
                .icon_size(IconSize::Small)
                .icon_color(Color::Muted)
        };

        h_flex()
            .w_full()
            .flex_none()
            .h(px(30.))
            .px_3()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().colors().border)
            .child(
                text("nb-run-all", "▶ Run all", Color::Success)
                    .tooltip(|_, cx| Tooltip::for_action("Run all cells", &RunAll, cx))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(RunAll), cx)),
            )
            .child(
                text("nb-add-code", "+ Code", Color::Muted)
                    .tooltip(|_, cx| Tooltip::for_action("Add code cell", &AddCodeBlock, cx))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(AddCodeBlock), cx)),
            )
            .child(
                text("nb-add-text", "+ Text", Color::Muted)
                    .tooltip(|_, cx| Tooltip::for_action("Add text cell", &AddMarkdownBlock, cx))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(AddMarkdownBlock), cx)),
            )
            .child(
                text("nb-restart", "Restart", Color::Muted)
                    .tooltip(|_, cx| Tooltip::for_action("Restart kernel", &RestartKernel, cx))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(RestartKernel), cx)),
            )
            .when(busy, |bar| {
                bar.child(
                    text("nb-stop", "■ Stop", Color::Error).on_click(cx.listener(|this, _, window, cx| {
                        this.interrupt_kernel(&InterruptKernel, window, cx)
                    })),
                )
            })
            .child(div().flex_1())
            .child(
                icon("nb-up", IconName::ArrowUp)
                    .tooltip(|_, cx| Tooltip::for_action("Move cell up", &MoveCellUp, cx))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(MoveCellUp), cx)),
            )
            .child(
                icon("nb-down", IconName::ArrowDown)
                    .tooltip(|_, cx| Tooltip::for_action("Move cell down", &MoveCellDown, cx))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(MoveCellDown), cx)),
            )
            .child(
                icon("nb-clear", IconName::ListX)
                    .tooltip(|_, cx| Tooltip::for_action("Clear all outputs", &ClearOutputs, cx))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(ClearOutputs), cx)),
            )
            .child(
                icon("nb-delete", IconName::Trash)
                    .tooltip(|_, cx| Tooltip::for_action("Delete cell", &DeleteCell, cx))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(DeleteCell), cx)),
            )
            .child(
                KernelSelector::new(
                    Box::new(move |spec: KernelSpecification, window, cx| {
                        if let Some(view) = view.upgrade() {
                            view.update(cx, |this, cx| this.change_kernel(spec, window, cx));
                        }
                    }),
                    self.worktree_id,
                    Button::new("kernel-selector", name.clone())
                        .label_size(LabelSize::Small)
                        .color(Color::Muted)
                        .end_icon(Icon::new(IconName::Circle).size(IconSize::XSmall).color(dot)),
                    Tooltip::text(format!("Kernel: {name} ({}). Click to change.", status.to_string())),
                )
                .with_handle(self.kernel_picker_handle.clone()),
            )
    }

'''

LAYOUT = '''            .bg(cx.theme().colors().editor_background)
            .child(self.render_toolbar(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .py_2()
                    .child(if self.cell_order.is_empty() {
                        self.render_empty_state(cx).into_any_element()
                    } else {
                        self.cell_list(window, cx).into_any_element()
                    }),
            )
    }
}

'''

PLAIN_GUTTER = '''    fn gutter(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_none()
            .h_full()
            .w(px(GUTTER_WIDTH))
            .border_r_1()
            .border_color(if self.selected() {
                cx.theme().colors().icon_accent
            } else {
                gpui::transparent_black()
            })
    }

'''

OUTPUT_GUTTER = '''    pub fn gutter_output(&self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().flex_none().w(px(GUTTER_WIDTH))
    }
}

'''

CODE_GUTTER = '''    fn gutter(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.is_executing;
        let count = match (running, self.execution_count) {
            (true, _) => "[*]".to_string(),
            (false, Some(count)) => format!("[{count}]"),
            (false, None) => "[ ]".to_string(),
        };
        v_flex()
            .flex_none()
            .w(px(GUTTER_WIDTH))
            .pt_1p5()
            .items_center()
            .child(
                IconButton::new(
                    "run-cell",
                    if running { IconName::Stop } else { IconName::PlayFilled },
                )
                .icon_size(IconSize::XSmall)
                .icon_color(if running {
                    Color::Error
                } else if self.selected {
                    Color::Success
                } else {
                    Color::Muted
                })
                .on_click(cx.listener(|this, _, window, cx| {
                    if this.is_executing {
                        window.dispatch_action(Box::new(InterruptKernel), cx);
                    } else {
                        this.run(window, cx);
                    }
                })),
            )
            .child(
                div()
                    .text_xs()
                    .font_buffer(cx)
                    .text_color(cx.theme().colors().editor_line_number)
                    .child(count),
            )
    }
}

'''

SOURCE = '''                        div().py_1().w_full().child(
                            div()
                                .relative()
                                .overflow_hidden()
                                .w_full()
                                .py_2()
                                .px_3p5()
                                .border_l_1()
                                .border_color(if self.selected || self.is_executing {
                                    cx.theme().colors().icon_accent
                                } else {
                                    cx.theme().colors().element_selected
                                })
                                .bg(cx.theme().colors().elevated_surface_background)
                                .child(div().w_full().child(self.editor.clone()))
                                .when(self.is_executing, |block| {
                                    block.child(
                                        div()
                                            .absolute()
                                            .bottom_0()
                                            .h(px(1.))
                                            .w(gpui::relative(0.22))
                                            .bg(cx.theme().colors().icon_accent)
                                            .with_animation(
                                                "cell-running",
                                                gpui::Animation::new(Duration::from_millis(1000))
                                                    .repeat(),
                                                |line, t| line.left(gpui::relative(t * 1.22 - 0.22)),
                                            ),
                                    )
                                }),
                        ),
                    ),
            )
'''


def offer_install(edit):
    """A missing kernel package: ask, then install it into the project's environment or a
    private one. Declining changes nothing."""
    edit("crates/repl/Cargo.toml", "nbformat.workspace = true\n", "nbformat.workspace = true\npaths.workspace = true\n")
    edit(UI, "const NOTEBOOK_EXTENSION: &str", OFFER_TYPES + "const NOTEBOOK_EXTENSION: &str")
    edit(UI, "    kernel_picker_handle: PopoverMenuHandle<Picker<KernelPickerDelegate>>,\n}\n",
         "    kernel_picker_handle: PopoverMenuHandle<Picker<KernelPickerDelegate>>,\n"
         "    offer: Option<KernelOffer>,\n}\n")
    edit(UI, "            kernel_picker_handle: PopoverMenuHandle::default(),\n",
         "            kernel_picker_handle: PopoverMenuHandle::default(),\n            offer: None,\n")
    edit(UI, "    fn find_kernel(\n", OFFER_METHODS + "    fn find_kernel(\n")
    # without a kernel, running must not wipe the cell's saved output
    edit(UI, "    fn execute_cell(&mut self, cell_id: CellId, window: &mut Window, cx: &mut Context<Self>) {\n",
         "    fn execute_cell(&mut self, cell_id: CellId, window: &mut Window, cx: &mut Context<Self>) {\n"
         "        if self.offer.is_some() {\n            return;\n        }\n")
    edit(UI, "        self.execution_requests.clear();\n        self.notebook_item\n",
         "        self.execution_requests.clear();\n        self.offer = None;\n        self.notebook_item\n")
    edit(UI, "            .child(self.render_toolbar(cx))\n",
         "            .child(self.render_toolbar(cx))\n            .children(self.render_offer(cx))\n")


OFFER_TYPES = '''#[derive(Clone)]
struct KernelOffer {
    question: String,
    steps: Vec<(PathBuf, Vec<String>)>,
    /// written once a private environment is complete
    marker: Option<PathBuf>,
    project_env: Option<crate::kernels::PythonEnvKernelSpecification>,
    wanted: Option<String>,
    language: String,
    installing: bool,
    error: Option<String>,
}

fn private_env() -> PathBuf {
    paths::data_dir().join("notebook-python")
}

fn private_kernel() -> KernelSpecification {
    let python = private_env().join(venv_python());
    KernelSpecification::Jupyter(LocalKernelSpecification {
        name: "python3".to_string(),
        path: python.clone(),
        kernelspec: JupyterKernelspec {
            argv: vec![
                python.to_string_lossy().into_owned(),
                "-m".to_string(),
                "ipykernel_launcher".to_string(),
                "-f".to_string(),
                "{connection_file}".to_string(),
            ],
            display_name: "Python 3 (semi-colon)".to_string(),
            language: "python".to_string(),
            interrupt_mode: None,
            metadata: None,
            env: None,
        },
    })
}

fn venv_python() -> &'static str {
    if cfg!(windows) {
        "Scripts/python.exe"
    } else {
        "bin/python"
    }
}

fn on_path(program: &str) -> Option<PathBuf> {
    let program = format!("{program}{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(&program))
        .find(|candidate| candidate.is_file())
}

/// Installs IRkernel into the user's R library and registers it, without needing Jupyter.
const INSTALL_R_KERNEL: &str = r#\"
lib <- Sys.getenv(\"R_LIBS_USER\")
dir.create(lib, recursive = TRUE, showWarnings = FALSE)
.libPaths(c(lib, .libPaths()))
if (!requireNamespace(\"IRkernel\", quietly = TRUE))
  install.packages(\"IRkernel\", lib = lib, repos = \"https://cloud.r-project.org\")
if (!requireNamespace(\"IRkernel\", quietly = TRUE)) stop(\"IRkernel did not install\")
spec <- if (Sys.info()[[\"sysname\"]] == \"Darwin\") \"~/Library/Jupyter/kernels/ir\" else \"~/.local/share/jupyter/kernels/ir\"
dir.create(spec, recursive = TRUE, showWarnings = FALSE)
writeLines('{\"argv\": [\"R\", \"--slave\", \"-e\", \"IRkernel::main()\", \"--args\", \"{connection_file}\"], \"display_name\": \"R\", \"language\": \"R\"}', file.path(spec, \"kernel.json\"))
\"#;

'''

OFFER_METHODS = '''    fn launch_found(
        &mut self,
        wanted: Option<String>,
        language: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.find_kernel(wanted.as_deref(), language, cx) {
            Some(spec) => self.launch_kernel_with_spec(spec, window, cx),
            None => self.kernel_errored(format!("no {language} kernel is installed"), cx),
        }
    }

    fn missing_package(
        &self,
        wanted: Option<String>,
        language: &str,
        cx: &App,
    ) -> Option<KernelOffer> {
        let store = ReplStore::global(cx).read(cx);
        let usable = |spec: &KernelSpecification| {
            spec.has_ipykernel() && spec.language().to_lowercase() == language
        };
        if store.selected_kernel(self.worktree_id).is_some_and(usable) {
            return None;
        }
        let specs = || store.kernel_specifications_for_worktree(self.worktree_id);
        let offer = |question: String, steps, marker, project_env| {
            Some(KernelOffer {
                question,
                steps,
                marker,
                project_env,
                wanted: wanted.clone(),
                language: language.to_string(),
                installing: false,
                error: None,
            })
        };
        let words = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
        match language {
            "python" => {
                let root = self
                    .project
                    .read(cx)
                    .worktree_for_id(self.worktree_id, cx)?
                    .read(cx)
                    .abs_path();
                let project_env = specs().find_map(|spec| match spec {
                    KernelSpecification::PythonEnv(env) if env.path.starts_with(&root) => Some(env),
                    _ => None,
                });
                if let Some(env) = project_env {
                    if env.has_ipykernel {
                        return None;
                    }
                    let python = env.path.to_string_lossy().into_owned();
                    let step = match on_path("uv") {
                        Some(uv) if env.is_uv() => {
                            (uv, words(&["pip", "install", "ipykernel", "--python", &python]))
                        }
                        _ => (env.path.clone(), words(&["-m", "pip", "install", "ipykernel"])),
                    };
                    return offer(
                        format!(
                            "Running cells needs ipykernel. Install it in this project's {}?",
                            env.name
                        ),
                        vec![step],
                        None,
                        Some(env.clone()),
                    );
                }
                if specs().any(usable) || private_env().join("ready").is_file() {
                    return None;
                }
                let python = on_path(if cfg!(windows) { "python" } else { "python3" })?;
                let dir = private_env();
                let target = dir.to_string_lossy().into_owned();
                offer(
                    "Running cells needs ipykernel. Install it in a private environment kept by semi-colon?"
                        .to_string(),
                    vec![
                        (python, words(&["-m", "venv", &target])),
                        (dir.join(venv_python()), words(&["-m", "pip", "install", "ipykernel"])),
                    ],
                    Some(dir.join("ready")),
                    None,
                )
            }
            "r" => {
                if specs().any(usable) {
                    return None;
                }
                let rscript = on_path("Rscript")?;
                offer(
                    "Running R cells needs the IRkernel package. Install it in your R library?"
                        .to_string(),
                    vec![(rscript, words(&["-e", INSTALL_R_KERNEL]))],
                    None,
                    None,
                )
            }
            _ => None,
        }
    }

    fn install_kernel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(offer) = self.offer.as_mut() else {
            return;
        };
        offer.installing = true;
        offer.error = None;
        let (steps, marker) = (offer.steps.clone(), offer.marker.clone());
        cx.notify();

        let install = cx.background_spawn(async move {
            for (program, args) in steps {
                let output = util::command::new_command(&program)
                    .args(&args)
                    .output()
                    .await?;
                if !output.status.success() {
                    let text = String::from_utf8_lossy(&output.stderr);
                    let reason = text.lines().rev().find(|line| !line.trim().is_empty());
                    anyhow::bail!("{}", reason.unwrap_or("unknown error"));
                }
            }
            if let Some(marker) = marker {
                std::fs::write(marker, "")?;
            }
            anyhow::Ok(())
        });

        cx.spawn_in(window, async move |this, cx| {
            let result = install.await;
            this.update_in(cx, |this, window, cx| {
                let Some(mut offer) = this.offer.take() else {
                    return;
                };
                match result {
                    Ok(()) => {
                        if let Some(env) = &offer.project_env {
                            ReplStore::global(cx)
                                .update(cx, |store, cx| store.mark_ipykernel_installed(cx, env));
                        }
                        this.launch_kernel(window, cx);
                    }
                    Err(error) => {
                        offer.installing = false;
                        offer.error = Some(error.to_string());
                        this.offer = Some(offer);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn render_offer(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let offer = self.offer.as_ref()?;
        let text = match (&offer.error, offer.installing) {
            (_, true) => "Installing. This can take a few minutes.".to_string(),
            (Some(error), false) => format!("Install failed: {error}"),
            (None, false) => offer.question.clone(),
        };
        let accept = if offer.error.is_some() { "Try again" } else { "Install" };
        Some(
            h_flex()
                .w_full()
                .flex_none()
                .px_3()
                .py_1()
                .gap_3()
                .border_b_1()
                .border_color(cx.theme().colors().border)
                .bg(cx.theme().colors().elevated_surface_background)
                .child(Label::new(text).size(LabelSize::Small))
                .child(div().flex_1())
                .when(!offer.installing, |bar| {
                    bar.child(
                        Button::new("kernel-install", accept)
                            .label_size(LabelSize::Small)
                            .color(Color::Accent)
                            .on_click(cx.listener(|this, _, window, cx| this.install_kernel(window, cx))),
                    )
                    .child(
                        Button::new("kernel-decline", "Not now")
                            .label_size(LabelSize::Small)
                            .color(Color::Muted)
                            .on_click(cx.listener(|this, _, window, cx| {
                                let Some(offer) = this.offer.take() else {
                                    return;
                                };
                                this.launch_found(offer.wanted, &offer.language, window, cx);
                                cx.notify();
                            })),
                    )
                }),
        )
    }

'''
