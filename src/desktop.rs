mod editor;
mod modals;
#[cfg(test)]
mod tests;
mod text_input;
mod widgets;

use crate::config::{Plan, RestorePlan, Scope, Store, extract_ssh_key, ssh_command_for_key};
use gpui::{
    App, Application, Bounds, ClipboardItem, Context, CursorStyle, Div, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    FontWeight, GlobalElementId, Hsla, InteractiveElement, IntoElement, KeyBinding, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement,
    PathBuilder, Pixels, Point, Render, SharedString, Stateful, StatefulInteractiveElement, Style,
    Styled, Subscription, TextRun, TitlebarOptions, UTF16Selection, UnderlineStyle, Window,
    WindowBounds, WindowOptions, actions, canvas, div, fill, point, prelude::*, px, relative, rgb,
    rgba, size,
};
use std::path::PathBuf;
use text_input::{TextChanged, TextInput};
use widgets::*;

const BG_DARK: u32 = 0x0f1218;
const BG_PANEL: u32 = 0x141820;
const BG_CARD: u32 = 0x1a1f29;
const BG_CARD_HOVER: u32 = 0x212734;
const BG_CARD_ACTIVE: u32 = 0x182a2e;
const BG_INPUT: u32 = 0x11151c;
const BORDER_SUBTLE: u32 = 0x2a3242;
const BORDER_ACTIVE: u32 = 0x64d8c8;
const TEXT_PRIMARY: u32 = 0xe8edf2;
const TEXT_MUTED: u32 = 0x8e9aad;
const ACCENT_TEAL: u32 = 0x64d8c8;
const ACCENT_TEAL_DARK: u32 = 0x164440;
const ACCENT_PURPLE: u32 = 0xb39cfb;
const ACCENT_PURPLE_DARK: u32 = 0x302652;
const WARN_AMBER: u32 = 0xf5b95f;
const WARN_BG: u32 = 0x443014;
const DANGER_RED: u32 = 0xf26e6e;
const DANGER_BG: u32 = 0x421a20;

const COMPACT_WINDOW_BREAKPOINT: f32 = 820.0;
const STACKED_SIDEBAR_BREAKPOINT: f32 = 640.0;
const TWO_COLUMN_BREAKPOINT: f32 = 540.0;
const THREE_COLUMN_BREAKPOINT: f32 = 620.0;

const AUTH_MODES: [(&str, &str); 3] = [
    ("Inherit", "Use global Git / gh credentials"),
    ("Personal Login", "Switch gh CLI user automatically"),
    ("GitHub App", "Act as iltumio through zyphe-agents"),
];

const SIGNING_FORMATS: [&str; 2] = ["GPG (openpgp)", "SSH (ssh)"];

actions!(
    bipolar_desktop,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
        Tab,
        TabPrev,
        CancelModal,
        Quit,
    ]
);

pub fn run(store: Store) -> anyhow::Result<()> {
    Application::new().run(move |cx: &mut App| {
        bind_keys(cx);

        let bounds = Bounds::centered(None, size(px(1180.0), px(860.0)), cx);
        let store = store.clone();
        if let Ok(window) = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(400.0), px(420.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Bipolar".into()),
                    ..Default::default()
                }),
                app_id: Some("dev.iltumio.Bipolar".into()),
                focus: true,
                ..Default::default()
            },
            move |window, cx| {
                let app = Desktop::new(store);
                cx.new(|cx| DesktopView::new(app, window, cx))
            },
        ) {
            let _ = window.update(cx, |view, window, cx| {
                window.focus(&view.focus_handle(cx));
                cx.activate(true);
            });
        }

        cx.on_window_closed(|cx| {
            cx.quit();
        })
        .detach();
        cx.on_action(|_: &Quit, cx| cx.quit());
    });
    Ok(())
}

fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some("TextInput")),
        KeyBinding::new("delete", Delete, Some("TextInput")),
        KeyBinding::new("left", Left, Some("TextInput")),
        KeyBinding::new("right", Right, Some("TextInput")),
        KeyBinding::new("shift-left", SelectLeft, Some("TextInput")),
        KeyBinding::new("shift-right", SelectRight, Some("TextInput")),
        KeyBinding::new("ctrl-a", SelectAll, Some("TextInput")),
        KeyBinding::new("cmd-a", SelectAll, Some("TextInput")),
        KeyBinding::new("ctrl-v", Paste, Some("TextInput")),
        KeyBinding::new("cmd-v", Paste, Some("TextInput")),
        KeyBinding::new("ctrl-c", Copy, Some("TextInput")),
        KeyBinding::new("cmd-c", Copy, Some("TextInput")),
        KeyBinding::new("ctrl-x", Cut, Some("TextInput")),
        KeyBinding::new("cmd-x", Cut, Some("TextInput")),
        KeyBinding::new("home", Home, Some("TextInput")),
        KeyBinding::new("end", End, Some("TextInput")),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, Some("TextInput")),
        KeyBinding::new("tab", Tab, None),
        KeyBinding::new("shift-tab", TabPrev, None),
        KeyBinding::new("escape", CancelModal, None),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("cmd-q", Quit, None),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShimState {
    Installed,
    Missing,
    Conflict,
}

#[derive(Clone, Debug)]
enum PendingSwitch {
    NewProfile,
    SelectFolder(PathBuf),
}

#[derive(Clone, Default, PartialEq, Eq)]
struct Editor {
    folder: String,
    name: String,
    email: String,
    signing: String,
    gpg_sign: Option<bool>,
    signing_format: usize,
    ssh_key: String,
    https_helper: bool,
    mode: usize,
    user: String,
    app_id: String,
    installation: String,
    key: String,
    loaded_gpg_format: Option<String>,
    loaded_ssh_cmd: Option<String>,
    loaded_cred_helper: Option<String>,
}

impl Editor {
    fn load(scope: &Scope, shim_path: &std::path::Path) -> anyhow::Result<Self> {
        let settings = crate::config::ProfileValues::read(&scope.file)?;
        let value = |key| settings.get(key).to_owned();
        let raw_gpg_format = value("gpg.format");
        let raw_ssh_cmd = value("core.sshCommand");
        let raw_cred_helper = value("credential.helper");
        let expected_helper = format!("!{} auth git-credential", shim_path.display());

        Ok(Self {
            folder: scope.folder.display().to_string(),
            name: value("user.name"),
            email: value("user.email"),
            signing: value("user.signingKey"),
            gpg_sign: crate::config::profile_signing(&scope.file)?,
            signing_format: usize::from(raw_gpg_format.eq_ignore_ascii_case("ssh")),
            ssh_key: extract_ssh_key(&raw_ssh_cmd).unwrap_or_default(),
            https_helper: raw_cred_helper == expected_helper
                || raw_cred_helper.ends_with("gh auth git-credential"),
            mode: match value("github.authMode").as_str() {
                "personal" => 1,
                "app" => 2,
                _ => 0,
            },
            user: value("github.user"),
            app_id: value("github.appId"),
            installation: value("github.installationId"),
            key: value("github.privateKey"),
            loaded_gpg_format: (!raw_gpg_format.is_empty()).then_some(raw_gpg_format),
            loaded_ssh_cmd: (!raw_ssh_cmd.is_empty()).then_some(raw_ssh_cmd),
            loaded_cred_helper: (!raw_cred_helper.is_empty()).then_some(raw_cred_helper),
        })
    }

    fn plan(&self, store: &Store, shim_path: &std::path::Path) -> anyhow::Result<Plan> {
        anyhow::ensure!(
            !self.folder.trim().is_empty(),
            "Choose a profile folder first"
        );
        let mut changes: Vec<_> = [
            ("user.name", &self.name),
            ("user.email", &self.email),
            ("user.signingKey", &self.signing),
            ("github.user", &self.user),
            ("github.appId", &self.app_id),
            ("github.installationId", &self.installation),
            ("github.privateKey", &self.key),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), (!value.is_empty()).then(|| value.clone())))
        .collect();

        changes.push((
            "github.authMode".into(),
            match self.mode {
                1 => Some("personal".into()),
                2 => Some("app".into()),
                _ => None,
            },
        ));

        changes.push((
            "commit.gpgSign".into(),
            self.gpg_sign.map(|sign| sign.to_string()),
        ));

        if self.signing_format == 1 {
            changes.push(("gpg.format".into(), Some("ssh".into())));
        } else if self.loaded_gpg_format.is_some() {
            changes.push(("gpg.format".into(), None));
        }

        if !self.ssh_key.trim().is_empty() {
            changes.push((
                "core.sshCommand".into(),
                Some(ssh_command_for_key(&self.ssh_key)),
            ));
        } else if self
            .loaded_ssh_cmd
            .as_deref()
            .is_some_and(|cmd| extract_ssh_key(cmd).is_some())
        {
            changes.push(("core.sshCommand".into(), None));
        }

        let helper_cmd = format!("!{} auth git-credential", shim_path.display());
        if self.https_helper {
            changes.push(("credential.helper".into(), Some(helper_cmd)));
        } else if self
            .loaded_cred_helper
            .as_deref()
            .is_some_and(|h| h == helper_cmd || h.ends_with("gh auth git-credential"))
        {
            changes.push(("credential.helper".into(), None));
        }

        store.plan(&PathBuf::from(&self.folder), &changes)
    }
}

#[derive(Clone)]
struct Desktop {
    store: Store,
    scopes: Vec<Scope>,
    selected: Option<PathBuf>,
    editor: Editor,
    saved_editor: Editor,
    preview: Option<Plan>,
    restore_preview: Option<RestorePlan>,
    removal: Option<PathBuf>,
    replace_shim: bool,
    pending_switch: Option<PendingSwitch>,
    status: String,
    is_error: bool,
    filter: String,
}

impl Desktop {
    fn new(store: Store) -> Self {
        let mut app = Self {
            store,
            scopes: Vec::new(),
            selected: None,
            editor: Editor::default(),
            saved_editor: Editor::default(),
            preview: None,
            restore_preview: None,
            removal: None,
            replace_shim: false,
            pending_switch: None,
            status: "Select a profile or add a folder. Changes are saved only after preview."
                .into(),
            is_error: false,
            filter: String::new(),
        };
        if let Err(error) = app.reload() {
            app.status = format!("Cannot read profiles: {error:#}");
            app.is_error = true;
        }
        app
    }

    fn is_dirty(&self) -> bool {
        self.editor != self.saved_editor
    }

    fn has_modal(&self) -> bool {
        self.preview.is_some()
            || self.restore_preview.is_some()
            || self.removal.is_some()
            || self.replace_shim
            || self.pending_switch.is_some()
    }

    fn cancel_modal(&mut self) -> bool {
        if self.preview.is_some() {
            self.preview = None;
            true
        } else if self.restore_preview.is_some() {
            self.restore_preview = None;
            true
        } else if self.removal.is_some() {
            self.removal = None;
            true
        } else if self.replace_shim {
            self.replace_shim = false;
            true
        } else if self.pending_switch.is_some() {
            self.pending_switch = None;
            true
        } else {
            false
        }
    }

    fn reload(&mut self) -> anyhow::Result<()> {
        self.scopes = self.store.scopes()?;
        Ok(())
    }

    fn shim_dir(&self) -> PathBuf {
        self.store.home.join(".local/bin")
    }

    fn shim_path(&self) -> PathBuf {
        self.shim_dir().join("gh")
    }

    fn shim_state(&self) -> ShimState {
        let path = self.shim_path();
        if path.symlink_metadata().is_err() {
            return ShimState::Missing;
        }
        if let Ok(exe) = std::env::current_exe()
            && let (Ok(target), Ok(current)) = (std::fs::canonicalize(&path), exe.canonicalize())
            && target == current
        {
            return ShimState::Installed;
        }
        ShimState::Conflict
    }

    fn install_shim(&mut self, replace: bool) -> anyhow::Result<()> {
        let path = crate::auth::install_wrapper(&self.shim_dir(), replace)?;
        self.replace_shim = false;
        self.is_error = false;
        self.status = format!(
            "Installed gh shim at {}. Ensure ~/.local/bin precedes /usr/bin on PATH.",
            path.display()
        );
        Ok(())
    }

    fn verify_auth(&mut self) {
        match crate::auth::verify_profile_auth(
            self.editor.mode,
            &self.editor.user,
            &self.editor.app_id,
            &self.editor.installation,
            &self.editor.key,
            &self.store.home,
        ) {
            Ok(msg) => {
                self.is_error = false;
                self.status = msg;
            }
            Err(error) => {
                self.is_error = true;
                self.status = format!("Auth verification failed: {error:#}");
            }
        }
    }

    fn request_switch(&mut self, target: PendingSwitch) {
        if self.is_dirty() {
            self.pending_switch = Some(target);
        } else {
            self.apply_switch(target);
        }
    }

    fn apply_switch(&mut self, target: PendingSwitch) {
        self.pending_switch = None;
        match target {
            PendingSwitch::NewProfile => {
                self.selected = None;
                self.editor = Editor::default();
                self.saved_editor = Editor::default();
                self.is_error = false;
                self.status = "Creating a new folder profile.".into();
            }
            PendingSwitch::SelectFolder(folder) => {
                let result = self.select_folder(folder);
                self.report(result);
            }
        }
    }

    fn select_folder(&mut self, folder: PathBuf) -> anyhow::Result<()> {
        let existing = self.scopes.iter().find(|s| s.folder == folder);
        let scope = existing.cloned().unwrap_or_else(|| Scope {
            file: folder.join(".gitconfig"),
            folder: folder.clone(),
            condition: String::new(),
            name: String::new(),
            email: String::new(),
            auth: String::new(),
        });
        let editor = Editor::load(&scope, &self.shim_path())?;
        self.selected = existing.map(|s| s.folder.clone());
        self.saved_editor = editor.clone();
        self.editor = editor;
        self.preview = None;
        self.pending_switch = None;
        self.is_error = false;
        self.status = if self.selected.is_some() {
            format!("Loaded profile for {}", folder.display())
        } else {
            format!("Configuring new profile for {}", folder.display())
        };
        Ok(())
    }

    fn prepare(&mut self) -> anyhow::Result<()> {
        self.preview = None;
        self.preview = Some(self.editor.plan(&self.store, &self.shim_path())?);
        self.is_error = false;
        Ok(())
    }

    fn save(&mut self) -> anyhow::Result<()> {
        let plan = self
            .preview
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Preview changes first"))?;
        let backups = self.store.apply(plan)?;
        let folder = plan.folder.clone();
        self.preview = None;
        self.reload()?;
        self.select_folder(folder)?;
        self.is_error = false;
        self.status = format!(
            "Saved. {} backup(s) created (up to 5 retained per directory).",
            backups.len()
        );
        Ok(())
    }

    fn export_backup(&mut self, destination: &std::path::Path) -> anyhow::Result<()> {
        let bundle = self.store.export_backup(destination)?;
        self.is_error = false;
        self.status = format!(
            "Saved {} profile(s) to {}.",
            bundle.profiles.len(),
            destination.display()
        );
        Ok(())
    }

    fn prepare_restore(&mut self, source: &std::path::Path) -> anyhow::Result<()> {
        self.restore_preview = None;
        self.restore_preview = Some(self.store.plan_restore(source)?);
        self.is_error = false;
        Ok(())
    }

    fn apply_restore(&mut self) -> anyhow::Result<()> {
        let plan = self
            .restore_preview
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Preview restore first"))?;
        let count = plan.files.len();
        let first_folder = plan.files.first().map(|f| f.folder.clone());
        let backups = self.store.apply_restore(plan)?;
        self.restore_preview = None;
        self.reload()?;
        if let Some(folder) = self.selected.clone().or(first_folder) {
            let _ = self.select_folder(folder);
        }
        self.is_error = false;
        self.status = format!(
            "Restored {count} profile(s). {} safety backup(s) created.",
            backups.len()
        );
        Ok(())
    }

    fn remove(&mut self) -> anyhow::Result<()> {
        let folder = self
            .removal
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Select a profile first"))?;
        self.store.remove(folder)?;
        self.removal = None;
        self.selected = None;
        self.editor = Editor::default();
        self.saved_editor = Editor::default();
        self.reload()?;
        self.is_error = false;
        self.status = "Include removed. Configuration file retained.".into();
        Ok(())
    }

    fn report(&mut self, result: anyhow::Result<()>) {
        if let Err(error) = result {
            self.is_error = true;
            self.status = format!("{error:#}");
        }
    }
}

struct DesktopView {
    app: Desktop,
    focus_handle: FocusHandle,
    filter_input: Entity<TextInput>,
    folder_input: Entity<TextInput>,
    name_input: Entity<TextInput>,
    email_input: Entity<TextInput>,
    signing_input: Entity<TextInput>,
    ssh_key_input: Entity<TextInput>,
    user_input: Entity<TextInput>,
    app_id_input: Entity<TextInput>,
    installation_input: Entity<TextInput>,
    key_input: Entity<TextInput>,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for DesktopView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl DesktopView {
    fn new(app: Desktop, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter_input =
            cx.new(|cx| TextInput::new(cx, app.filter.clone(), "Filter by name, path, or email…"));
        let folder_input = cx.new(|cx| {
            let mut input = TextInput::new(
                cx,
                app.editor.folder.clone(),
                "/home/user/work or ~/projects/client",
            );
            input.set_enabled(app.selected.is_none(), cx);
            input
        });
        let name_input = cx.new(|cx| TextInput::new(cx, app.editor.name.clone(), "e.g. Jane Doe"));
        let email_input =
            cx.new(|cx| TextInput::new(cx, app.editor.email.clone(), "e.g. jane@company.com"));
        let signing_input = cx.new(|cx| {
            TextInput::new(
                cx,
                app.editor.signing.clone(),
                "GPG key fingerprint or ~/.ssh/id_ed25519.pub",
            )
        });
        let ssh_key_input = cx.new(|cx| {
            TextInput::new(
                cx,
                app.editor.ssh_key.clone(),
                "~/.ssh/id_ed25519_work (leaves default SSH agent if empty)",
            )
        });
        let user_input = cx.new(|cx| TextInput::new(cx, app.editor.user.clone(), "e.g. octocat"));
        let app_id_input =
            cx.new(|cx| TextInput::new(cx, app.editor.app_id.clone(), "Numeric GitHub App ID"));
        let installation_input = cx.new(|cx| {
            TextInput::new(
                cx,
                app.editor.installation.clone(),
                "Numeric Installation ID",
            )
        });
        let key_input =
            cx.new(|cx| TextInput::new(cx, app.editor.key.clone(), "/path/to/private-key.pem"));

        let subscriptions = vec![
            cx.subscribe(&filter_input, |this, input, _: &TextChanged, cx| {
                this.app.filter = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&folder_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.folder = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&name_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.name = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&email_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.email = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&signing_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.signing = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&ssh_key_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.ssh_key = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&user_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.user = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&app_id_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.app_id = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&installation_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.installation = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.subscribe(&key_input, |this, input, _: &TextChanged, cx| {
                this.app.editor.key = input.read(cx).text().to_owned();
                cx.notify();
            }),
        ];

        Self {
            app,
            focus_handle: cx.focus_handle(),
            filter_input,
            folder_input,
            name_input,
            email_input,
            signing_input,
            ssh_key_input,
            user_input,
            app_id_input,
            installation_input,
            key_input,
            _subscriptions: subscriptions,
        }
    }

    fn sync_inputs_from_app(&mut self, cx: &mut Context<Self>) {
        let modal = self.app.has_modal();
        let filter = self.app.filter.clone();
        let editor = self.app.editor.clone();
        let folder_enabled = self.app.selected.is_none() && !modal;

        self.filter_input.update(cx, |input, cx| {
            input.set_text(filter, cx);
            input.set_enabled(!modal, cx);
        });
        self.folder_input.update(cx, |input, cx| {
            input.set_text(editor.folder, cx);
            input.set_enabled(folder_enabled, cx);
        });
        self.name_input.update(cx, |input, cx| {
            input.set_text(editor.name, cx);
            input.set_enabled(!modal, cx);
        });
        self.email_input.update(cx, |input, cx| {
            input.set_text(editor.email, cx);
            input.set_enabled(!modal, cx);
        });
        self.signing_input.update(cx, |input, cx| {
            input.set_text(editor.signing, cx);
            input.set_enabled(!modal, cx);
        });
        self.ssh_key_input.update(cx, |input, cx| {
            input.set_text(editor.ssh_key, cx);
            input.set_enabled(!modal, cx);
        });
        self.user_input.update(cx, |input, cx| {
            input.set_text(editor.user, cx);
            input.set_enabled(!modal, cx);
        });
        self.app_id_input.update(cx, |input, cx| {
            input.set_text(editor.app_id, cx);
            input.set_enabled(!modal, cx);
        });
        self.installation_input.update(cx, |input, cx| {
            input.set_text(editor.installation, cx);
            input.set_enabled(!modal, cx);
        });
        self.key_input.update(cx, |input, cx| {
            input.set_text(editor.key, cx);
            input.set_enabled(!modal, cx);
        });
    }

    fn on_tab(&mut self, _: &Tab, window: &mut Window, _: &mut Context<Self>) {
        if !self.app.has_modal() {
            window.focus_next();
        }
    }

    fn on_tab_prev(&mut self, _: &TabPrev, window: &mut Window, _: &mut Context<Self>) {
        if !self.app.has_modal() {
            window.focus_prev();
        }
    }

    fn on_cancel_modal(&mut self, _: &CancelModal, _: &mut Window, cx: &mut Context<Self>) {
        if self.app.cancel_modal() {
            self.sync_inputs_from_app(cx);
            cx.notify();
        }
    }

    fn render_header(&mut self, cx: &mut Context<Self>) -> Div {
        let shim_state = self.app.shim_state();

        div()
            .w_full()
            .bg(rgb(BG_PANEL))
            .border_b_1()
            .border_color(rgb(BORDER_SUBTLE))
            .px(px(20.0))
            .py(px(12.0))
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(draw_logo())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(18.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(TEXT_PRIMARY))
                                    .child("Bipolar"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb(TEXT_MUTED))
                                    .child("Directory-Scoped Git & GitHub Identity Manager"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(primary_button("btn-new-profile", "+ New Profile").on_click(
                        cx.listener(|this, _, _, cx| {
                            this.app.request_switch(PendingSwitch::NewProfile);
                            this.sync_inputs_from_app(cx);
                            cx.notify();
                        }),
                    ))
                    .child(
                        secondary_button("btn-reload", "⟳ Reload").on_click(cx.listener(
                            |this, _, _, cx| {
                                let result = this.app.reload();
                                this.app.report(result);
                                this.sync_inputs_from_app(cx);
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        secondary_button("btn-backup", "Backup…").on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(path) = rfd::FileDialog::new()
                                    .set_title("Save Bipolar profiles backup")
                                    .set_file_name("bipolar-backup.json")
                                    .add_filter("JSON Backup", &["json"])
                                    .save_file()
                                {
                                    let result = this.app.export_backup(&path);
                                    this.app.report(result);
                                    cx.notify();
                                }
                            },
                        )),
                    )
                    .child(
                        secondary_button("btn-restore", "Restore…").on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(path) = rfd::FileDialog::new()
                                    .set_title("Restore Bipolar profiles from backup")
                                    .add_filter("JSON Backup", &["json"])
                                    .pick_file()
                                {
                                    let result = this.app.prepare_restore(&path);
                                    this.app.report(result);
                                    this.sync_inputs_from_app(cx);
                                    cx.notify();
                                }
                            },
                        )),
                    )
                    .child(
                        secondary_button("btn-clean-backups", "Clean Backups").on_click(
                            cx.listener(|this, _, _, cx| {
                                match this.app.store.clean_backups() {
                                    Ok(removed) => {
                                        this.app.is_error = false;
                                        this.app.status =
                                            format!("Removed {removed} backup file(s).");
                                    }
                                    Err(error) => this.app.report(Err(error)),
                                }
                                cx.notify();
                            }),
                        ),
                    )
                    .child(self.render_shim_header_action(shim_state, cx)),
            )
    }

    fn render_shim_header_action(&mut self, shim_state: ShimState, cx: &mut Context<Self>) -> Div {
        match shim_state {
            ShimState::Installed => div().flex().flex_row().items_center().child(badge(
                "✓ gh shim active",
                ACCENT_TEAL,
                ACCENT_TEAL_DARK,
            )),
            ShimState::Missing => div().flex().flex_row().items_center().child(
                secondary_button("btn-install-shim-hdr", "⚡ Install gh Shim").on_click(
                    cx.listener(|this, _, _, cx| {
                        let result = this.app.install_shim(false);
                        this.app.report(result);
                        cx.notify();
                    }),
                ),
            ),
            ShimState::Conflict => div().flex().flex_row().items_center().child(
                secondary_button("btn-replace-shim-hdr", "⚡ Replace gh Shim…").on_click(
                    cx.listener(|this, _, _, cx| {
                        this.app.replace_shim = true;
                        this.sync_inputs_from_app(cx);
                        cx.notify();
                    }),
                ),
            ),
        }
    }

    fn render_status_bar(&self, compact_window: bool) -> Div {
        let dot_color = if self.app.is_error {
            DANGER_RED
        } else {
            ACCENT_TEAL
        };
        let text_color = if self.app.is_error {
            DANGER_RED
        } else {
            TEXT_MUTED
        };

        div()
            .w_full()
            .bg(rgb(BG_PANEL))
            .border_t_1()
            .border_color(rgb(BORDER_SUBTLE))
            .px(px(18.0))
            .py(px(8.0))
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded(px(4.0))
                    .flex_shrink_0()
                    .bg(rgb(dot_color)),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(rgb(text_color))
                    .child(self.app.status.clone()),
            )
            .when(!compact_window, |this| {
                this.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(TEXT_MUTED))
                        .child(format!("·  Global: {}", self.app.store.global.display())),
                )
            })
    }

    fn render_sidebar(
        &mut self,
        stacked: bool,
        compact_window: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let query = self.app.filter.trim().to_lowercase();
        let filtered_scopes: Vec<(usize, Scope)> = self
            .app
            .scopes
            .iter()
            .cloned()
            .enumerate()
            .filter(|(_, scope)| {
                if query.is_empty() {
                    return true;
                }
                let title = scope
                    .folder
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase();
                let folder_str = scope.folder.display().to_string().to_lowercase();
                title.contains(&query)
                    || folder_str.contains(&query)
                    || scope.email.to_lowercase().contains(&query)
                    || scope.name.to_lowercase().contains(&query)
            })
            .collect();

        let selected = self.app.selected.clone();
        let has_scopes = !self.app.scopes.is_empty();

        let container = div()
            .bg(rgb(BG_PANEL))
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(8.0));

        let container = if stacked {
            container
                .w_full()
                .max_h(px(230.0))
                .border_b_1()
                .border_color(rgb(BORDER_SUBTLE))
        } else {
            container
                .w(px(if compact_window { 235.0 } else { 290.0 }))
                .flex_shrink_0()
                .h_full()
                .border_r_1()
                .border_color(rgb(BORDER_SUBTLE))
        };

        container
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(TEXT_MUTED))
                            .child("PROFILES"),
                    )
                    .child(badge(
                        &self.app.scopes.len().to_string(),
                        ACCENT_TEAL,
                        ACCENT_TEAL_DARK,
                    )),
            )
            .child(self.filter_input.clone())
            .child(
                div()
                    .id("profiles-list-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .map(|list| {
                        if !has_scopes {
                            list.child(
                                div()
                                    .w_full()
                                    .p(px(14.0))
                                    .rounded(px(10.0))
                                    .bg(rgb(BG_CARD))
                                    .border_1()
                                    .border_color(rgb(BORDER_SUBTLE))
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .text_size(px(13.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(TEXT_PRIMARY))
                                            .child("No folder profiles yet"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(rgb(TEXT_MUTED))
                                            .child(
                                                "Click '+ New Profile' to bind a directory to a Git identity and GitHub account.",
                                            ),
                                    ),
                            )
                        } else {
                            list.children(filtered_scopes.into_iter().map(|(ix, scope)| {
                                let is_selected = selected.as_ref() == Some(&scope.folder);
                                let folder = scope.folder.clone();
                                profile_card(ix, &scope, is_selected).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.app.request_switch(PendingSwitch::SelectFolder(
                                            folder.clone(),
                                        ));
                                        this.sync_inputs_from_app(cx);
                                        cx.notify();
                                    },
                                ))
                            }))
                        }
                    }),
            )
    }
}

impl Render for DesktopView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inputs_from_app(cx);

        let viewport = window.viewport_size();
        let viewport_w: f32 = viewport.width.into();
        let compact_window = viewport_w < COMPACT_WINDOW_BREAKPOINT;
        let stacked_sidebar = viewport_w < STACKED_SIDEBAR_BREAKPOINT;
        let sidebar_w = if stacked_sidebar {
            0.0
        } else if compact_window {
            235.0
        } else {
            290.0
        };
        let editor_w = (viewport_w - sidebar_w - 40.0).max(240.0);
        let two_col = editor_w >= TWO_COLUMN_BREAKPOINT;
        let three_col = editor_w >= THREE_COLUMN_BREAKPOINT;

        let header = self.render_header(cx);
        let sidebar = self.render_sidebar(stacked_sidebar, compact_window, cx);
        let editor = self.render_editor(compact_window, two_col, three_col, cx);
        let status_bar = self.render_status_bar(compact_window);
        let modal = self.render_modal(cx);

        div()
            .id("bipolar-root")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_tab))
            .on_action(cx.listener(Self::on_tab_prev))
            .on_action(cx.listener(Self::on_cancel_modal))
            .size_full()
            .relative()
            .bg(rgb(BG_DARK))
            .text_color(rgb(TEXT_PRIMARY))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .map(|body| {
                        if stacked_sidebar {
                            body.flex_col()
                        } else {
                            body.flex_row()
                        }
                    })
                    .overflow_hidden()
                    .child(sidebar)
                    .child(editor),
            )
            .child(status_bar)
            .children(modal)
    }
}
