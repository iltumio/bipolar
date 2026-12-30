use super::*;

impl DesktopView {
    pub(super) fn render_modal(&mut self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        if let Some(plan) = self.app.preview.clone() {
            return Some(self.render_preview_modal(&plan, cx));
        }
        if let Some(plan) = self.app.restore_preview.clone() {
            return Some(self.render_restore_modal(&plan, cx));
        }
        if let Some(folder) = self.app.removal.clone() {
            return Some(self.render_remove_modal(&folder, cx));
        }
        if self.app.replace_shim {
            let shim_path = self.app.shim_path();
            return Some(self.render_replace_shim_modal(&shim_path, cx));
        }
        if let Some(target) = self.app.pending_switch.clone() {
            return Some(self.render_discard_modal(target, cx));
        }
        None
    }

    fn render_preview_modal(&mut self, plan: &Plan, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = plan.preview();
        let is_error = self.app.is_error;
        let status = self.app.status.clone();

        modal_backdrop("modal-preview-backdrop").child(
            modal_card("modal-preview-card", px(760.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(18.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(TEXT_PRIMARY))
                                .child("Review Configuration Changes"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(rgb(TEXT_MUTED))
                                .child(
                                    "Verify the exact before/after configuration files before applying. Backups are created automatically.",
                                ),
                        ),
                )
                .child(
                    div()
                        .id("preview-diff-scroll")
                        .w_full()
                        .max_h(px(440.0))
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .bg(rgb(BG_INPUT))
                        .border_1()
                        .border_color(rgb(BORDER_SUBTLE))
                        .overflow_y_scroll()
                        .child(render_diff(&text)),
                )
                .when(is_error, |this| {
                    this.child(
                        div()
                            .text_size(px(12.5))
                            .text_color(rgb(DANGER_RED))
                            .child(status),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            secondary_button("btn-modal-cancel-preview", "Cancel").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.app.preview = None;
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            primary_button("btn-modal-save-config", "Save Configuration").on_click(
                                cx.listener(|this, _, _, cx| {
                                    let result = this.app.save();
                                    this.app.report(result);
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        ),
                ),
        )
    }

    fn render_restore_modal(
        &mut self,
        plan: &RestorePlan,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let text = plan.preview();
        let count = plan.files.len();
        let is_error = self.app.is_error;
        let status = self.app.status.clone();

        modal_backdrop("modal-restore-backdrop").child(
            modal_card("modal-restore-card", px(760.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(18.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(TEXT_PRIMARY))
                                .child(format!("Restore {count} Profile(s) from Backup")),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(rgb(TEXT_MUTED))
                                .child(
                                    "Review the profile files and global includes that will be created or updated. Safety backups are created automatically.",
                                ),
                        ),
                )
                .child(
                    div()
                        .id("restore-diff-scroll")
                        .w_full()
                        .max_h(px(440.0))
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .bg(rgb(BG_INPUT))
                        .border_1()
                        .border_color(rgb(BORDER_SUBTLE))
                        .overflow_y_scroll()
                        .child(render_diff(&text)),
                )
                .when(is_error, |this| {
                    this.child(
                        div()
                            .text_size(px(12.5))
                            .text_color(rgb(DANGER_RED))
                            .child(status),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            secondary_button("btn-modal-restore-cancel", "Cancel").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.app.restore_preview = None;
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            primary_button("btn-modal-restore-confirm", "Restore Profiles")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let result = this.app.apply_restore();
                                    this.app.report(result);
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                })),
                        ),
                ),
        )
    }

    fn render_remove_modal(
        &mut self,
        folder: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let is_error = self.app.is_error;
        let status = self.app.status.clone();

        modal_backdrop("modal-remove-backdrop").child(
            modal_card("modal-remove-card", px(440.0))
                .child(
                    div()
                        .text_size(px(18.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT_PRIMARY))
                        .child("Remove this folder include?"),
                )
                .child(
                    div()
                        .w_full()
                        .p(px(10.0))
                        .rounded(px(8.0))
                        .bg(rgb(BG_INPUT))
                        .border_1()
                        .border_color(rgb(BORDER_SUBTLE))
                        .text_size(px(13.0))
                        .text_color(rgb(ACCENT_TEAL))
                        .child(folder.display().to_string()),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(TEXT_MUTED))
                        .child(
                            "Only the includeIf entry in your global .gitconfig will be removed. The folder's .gitconfig file will be kept untouched.",
                        ),
                )
                .when(is_error, |this| {
                    this.child(
                        div()
                            .text_size(px(12.5))
                            .text_color(rgb(DANGER_RED))
                            .child(status),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            secondary_button("btn-modal-remove-cancel", "Cancel").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.app.removal = None;
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            danger_button("btn-modal-remove-confirm", "Remove Include").on_click(
                                cx.listener(|this, _, _, cx| {
                                    let result = this.app.remove();
                                    this.app.report(result);
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        ),
                ),
        )
    }

    fn render_replace_shim_modal(
        &mut self,
        shim_path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        modal_backdrop("modal-replace-shim-backdrop").child(
            modal_card("modal-replace-shim-card", px(460.0))
                .child(
                    div()
                        .text_size(px(18.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT_PRIMARY))
                        .child("Replace existing gh executable?"),
                )
                .child(
                    div()
                        .w_full()
                        .p(px(10.0))
                        .rounded(px(8.0))
                        .bg(rgb(BG_INPUT))
                        .border_1()
                        .border_color(rgb(BORDER_SUBTLE))
                        .text_size(px(13.0))
                        .text_color(rgb(ACCENT_TEAL))
                        .child(shim_path.display().to_string()),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(TEXT_MUTED))
                        .child(
                            "The existing file will be backed up alongside it before creating the symlink to Bipolar.",
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            secondary_button("btn-modal-replace-shim-cancel", "Cancel").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.app.replace_shim = false;
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            primary_button("btn-modal-replace-shim-confirm", "Backup & Replace")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let result = this.app.install_shim(true);
                                    this.app.report(result);
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                })),
                        ),
                ),
        )
    }

    fn render_discard_modal(
        &mut self,
        target: PendingSwitch,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        modal_backdrop("modal-discard-backdrop").child(
            modal_card("modal-discard-card", px(420.0))
                .child(
                    div()
                        .text_size(px(18.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT_PRIMARY))
                        .child("Discard unsaved changes?"),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(TEXT_MUTED))
                        .child(
                            "You have modified the current profile without saving. Switching profiles will discard your edits.",
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            secondary_button("btn-modal-discard-cancel", "Keep Editing").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.app.pending_switch = None;
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            danger_button("btn-modal-discard-confirm", "Discard & Switch")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.apply_switch(target.clone());
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                })),
                        ),
                ),
        )
    }
}

fn modal_backdrop(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .occlude()
        .absolute()
        .inset_0()
        .bg(rgba(0x05070acc))
        .flex()
        .items_center()
        .justify_center()
        .p(px(16.0))
}

fn modal_card(id: impl Into<ElementId>, max_width: Pixels) -> Stateful<Div> {
    div()
        .id(id)
        .occlude()
        .w_full()
        .max_w(max_width)
        .max_h(relative(0.92))
        .p(px(18.0))
        .rounded(px(12.0))
        .bg(rgb(BG_PANEL))
        .border_1()
        .border_color(rgb(BORDER_SUBTLE))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .overflow_hidden()
}

fn render_diff(text: &str) -> Div {
    let lines: Vec<Div> = text
        .lines()
        .map(|line| {
            let color = if line.starts_with("---") {
                DANGER_RED
            } else if line.starts_with("+++") {
                ACCENT_TEAL
            } else if line == "CURRENT:" || line == "PROPOSED:" {
                ACCENT_PURPLE
            } else {
                TEXT_PRIMARY
            };
            div()
                .text_size(px(12.5))
                .text_color(rgb(color))
                .child(line.to_owned())
        })
        .collect();

    div().flex().flex_col().gap(px(3.0)).children(lines)
}
