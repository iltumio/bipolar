use super::*;

impl DesktopView {
    pub(super) fn render_editor(
        &mut self,
        compact_window: bool,
        two_col: bool,
        three_col: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let is_editing = self.app.selected.is_some();
        let dirty = self.app.is_dirty();
        let folder_str = self.app.editor.folder.trim().to_owned();
        let gpg_sign = self.app.editor.gpg_sign;
        let signing_format = self.app.editor.signing_format;
        let mode = self.app.editor.mode;
        let https_helper = self.app.editor.https_helper;
        let shim_dir = self.app.shim_dir();
        let shim_path = self.app.shim_path();
        let shim_state = self.app.shim_state();
        let path_ok = crate::auth::shim_precedes_usr_bin(&shim_dir);
        let h_pad = if compact_window { px(16.0) } else { px(24.0) };

        div()
            .id("editor-main-scroll")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .bg(rgb(BG_DARK))
            .overflow_y_scroll()
            .px(h_pad)
            .py(px(18.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(TEXT_PRIMARY))
                                    .child(if is_editing {
                                        "Edit Folder Profile"
                                    } else {
                                        "New Folder Profile"
                                    }),
                            )
                            .child(if is_editing {
                                badge("ACTIVE INCLUDE", ACCENT_TEAL, ACCENT_TEAL_DARK)
                            } else {
                                badge("NEW SCOPE", ACCENT_PURPLE, ACCENT_PURPLE_DARK)
                            })
                            .when(dirty, |this| {
                                this.child(badge("MODIFIED", WARN_AMBER, WARN_BG))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(rgb(TEXT_MUTED))
                            .child(
                                "Repositories inside this directory automatically inherit these settings. Unmanaged Git keys are preserved.",
                            ),
                    ),
            )
            .child(
                section_card(
                    "Target Directory",
                    "Git applies this profile via includeIf.gitdir for any repository underneath this path.",
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(180.0))
                                .child(self.folder_input.clone()),
                        )
                        .child(
                            secondary_button("btn-browse-folder", "Browse…").on_click(cx.listener(
                                |this, _, _, cx| {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .set_title("Choose a profile folder")
                                        .pick_folder()
                                    {
                                        this.app
                                            .request_switch(PendingSwitch::SelectFolder(path));
                                        this.sync_inputs_from_app(cx);
                                        cx.notify();
                                    }
                                },
                            )),
                        ),
                )
                .when(!folder_str.is_empty(), |this| {
                    let target_cfg = PathBuf::from(&folder_str).join(".gitconfig");
                    this.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(TEXT_MUTED))
                            .child(format!("Config file: {}", target_cfg.display())),
                    )
                }),
            )
            .child(
                section_card(
                    "Git Commit Identity & Signing",
                    "Author details, commit signing, and SSH identity for repositories inside this folder.",
                )
                .child(responsive_two_columns(
                    two_col,
                    field_with_hint("Author Name", self.name_input.clone()),
                    field_with_hint("Author Email", self.email_input.clone()),
                ))
                .child(responsive_two_columns(
                    two_col,
                    field_with_hint("Signing Key (optional)", self.signing_input.clone()),
                    self.render_signing_options(gpg_sign, signing_format, cx),
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(TEXT_PRIMARY))
                                .child("Dedicated SSH Identity Key (optional, sets core.sshCommand)"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(180.0))
                                        .child(self.ssh_key_input.clone()),
                                )
                                .child(
                                    secondary_button("btn-choose-ssh-key", "Choose SSH Key…")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let Some(path) = rfd::FileDialog::new()
                                                .set_title("Select SSH private key")
                                                .pick_file()
                                            {
                                                this.app.editor.ssh_key =
                                                    path.display().to_string();
                                                this.sync_inputs_from_app(cx);
                                                cx.notify();
                                            }
                                        })),
                                ),
                        ),
                ),
            )
            .child(
                section_card(
                    "GitHub Authentication & Credential Helper",
                    "Used by the Bipolar gh wrapper and Git HTTPS credential helper. Keys stay in their existing files.",
                )
                .child(
                    div()
                        .flex()
                        .map(|el| if three_col { el.flex_row() } else { el.flex_col() })
                        .gap(px(8.0))
                        .children(AUTH_MODES.iter().enumerate().map(|(index, (title, subtitle))| {
                            let active = mode == index;
                            mode_tile(index, title, subtitle, active).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.app.editor.mode = index;
                                    cx.notify();
                                },
                            ))
                        })),
                )
                .child(self.render_auth_mode_details(mode, two_col, cx))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            checkbox_row(
                                "chk-https-helper",
                                https_helper,
                                "Use Bipolar gh shim as Git HTTPS credential helper",
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.app.editor.https_helper = !this.app.editor.https_helper;
                                cx.notify();
                            })),
                        )
                        .child(
                            secondary_button("btn-verify-auth", "✓ Verify Authentication")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.app.verify_auth();
                                    cx.notify();
                                })),
                        ),
                )
                .child(self.render_shim_box(shim_state, &shim_dir, &shim_path, path_ok, cx)),
            )
            .child(
                div()
                    .pt(px(4.0))
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        primary_button("btn-preview-save", "Preview & Save Changes…").on_click(
                            cx.listener(|this, _, _, cx| {
                                let result = this.app.prepare();
                                this.app.report(result);
                                this.sync_inputs_from_app(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .when(dirty, |this| {
                        this.child(
                            secondary_button("btn-revert-edits", "Revert Edits").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.app.editor = this.app.saved_editor.clone();
                                    this.app.is_error = false;
                                    this.app.status = "Reverted unsaved changes.".into();
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        )
                    })
                    .when(is_editing, |this| {
                        this.child(
                            danger_button("btn-remove-include", "Remove Include…").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.app.removal = this.app.selected.clone();
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }),
                            ),
                        )
                    }),
            )
    }

    fn render_signing_options(
        &mut self,
        gpg_sign: Option<bool>,
        signing_format: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(TEXT_PRIMARY))
                    .child("Commit Signing Options"),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(TEXT_MUTED))
                            .child("Sign commits"),
                    )
                    .children(
                        [
                            ("Inherit", None),
                            ("Enabled", Some(true)),
                            ("Disabled", Some(false)),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(idx, (label, value))| {
                            signing_choice(("signing-mode", idx), label, gpg_sign == value)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.editor.gpg_sign = value;
                                    cx.notify();
                                }))
                        }),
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
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(TEXT_MUTED))
                            .child("Format:"),
                    )
                    .children(SIGNING_FORMATS.iter().enumerate().map(|(idx, label)| {
                        signing_choice(("signing-format-pill", idx), label, signing_format == idx)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.app.editor.signing_format = idx;
                                cx.notify();
                            }))
                    })),
            )
    }

    fn render_auth_mode_details(
        &mut self,
        mode: usize,
        two_col: bool,
        _cx: &mut Context<Self>,
    ) -> Div {
        match mode {
            1 => div().pt(px(4.0)).child(field_with_hint(
                "GitHub Username (already signed in with `gh auth login`)",
                self.user_input.clone(),
            )),
            2 => div()
                .pt(px(4.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(responsive_two_columns(
                    two_col,
                    field_with_hint("App ID", self.app_id_input.clone()),
                    field_with_hint("Installation ID", self.installation_input.clone()),
                ))
                .child("Uses ~/.local/bin/zyphe-gh-auth and the keyring. Authorize with zyphe-gh-auth start, then finish. No private key is needed."),
            _ => div(),
        }
    }

    fn render_shim_box(
        &mut self,
        shim_state: ShimState,
        shim_dir: &std::path::Path,
        shim_path: &std::path::Path,
        path_ok: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .w_full()
            .px(px(12.0))
            .py(px(10.0))
            .rounded(px(8.0))
            .bg(rgb(BG_INPUT))
            .border_1()
            .border_color(rgb(BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(TEXT_PRIMARY))
                            .child("Native Rust gh Shim"),
                    )
                    .child(match shim_state {
                        ShimState::Installed => badge("INSTALLED", ACCENT_TEAL, ACCENT_TEAL_DARK),
                        ShimState::Missing => {
                            badge("NOT INSTALLED", ACCENT_PURPLE, ACCENT_PURPLE_DARK)
                        }
                        ShimState::Conflict => badge("EXISTING FILE", DANGER_RED, DANGER_BG),
                    })
                    .when(!path_ok, |this| {
                        this.child(badge("PATH ORDER WARNING", WARN_AMBER, WARN_BG))
                    })
                    .child(match shim_state {
                        ShimState::Installed => {
                            secondary_button("btn-reinstall-shim", "Reinstall Shim").on_click(
                                cx.listener(|this, _, _, cx| {
                                    let result = this.app.install_shim(true);
                                    this.app.report(result);
                                    cx.notify();
                                }),
                            )
                        }
                        ShimState::Missing => primary_button("btn-install-shim", "Install gh Shim")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let result = this.app.install_shim(false);
                                this.app.report(result);
                                cx.notify();
                            })),
                        ShimState::Conflict => secondary_button(
                            "btn-replace-existing-gh",
                            "Replace Existing gh…",
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.replace_shim = true;
                            this.sync_inputs_from_app(cx);
                            cx.notify();
                        })),
                    }),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(TEXT_MUTED))
                    .child(format!(
                        "{}  ·  Helper: !{} auth git-credential",
                        shim_path.display(),
                        shim_path.display()
                    )),
            )
            .when(!path_ok, |this| {
                this.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(WARN_AMBER))
                        .child(format!(
                            "Note: {} is not before /usr/bin on PATH. Add it to PATH so `gh` invokes the shim.",
                            shim_dir.display()
                        )),
                )
            })
    }
}
