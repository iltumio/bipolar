use super::*;
use gpui::TestAppContext;

fn fixture() -> (tempfile::TempDir, Desktop, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("personal");
    std::fs::create_dir(&folder).unwrap();
    let store = Store {
        global: temp.path().join("global.gitconfig"),
        home: temp.path().to_path_buf(),
    };
    let mut app = Desktop::new(store);
    app.select_folder(folder.clone()).unwrap();
    app.editor.name = "Personal Developer".into();
    app.editor.email = "personal@example.com".into();
    (temp, app, folder)
}

fn render_at(app: &mut Desktop, width: f32, height: f32) {
    let mut cx = TestAppContext::single();
    let snapshot = app.clone();
    let (_view, vcx) = cx.add_window_view(|window, cx| DesktopView::new(snapshot, window, cx));
    vcx.simulate_resize(size(px(width), px(height)));
    vcx.run_until_parked();
}

fn render(app: &mut Desktop) {
    render_at(app, 1180.0, 860.0);
    render_at(app, 420.0, 700.0);
}

#[test]
fn desktop_preview_save_and_remove() {
    let (_temp, mut app, folder) = fixture();
    render(&mut app);
    assert!(app.save().is_err());
    app.prepare().unwrap();
    render(&mut app);
    assert!(!app.store.global.exists());
    assert!(!folder.join(".gitconfig").exists());
    app.save().unwrap();
    assert_eq!(app.scopes.len(), 1);
    assert_eq!(
        crate::config::value(&folder.join(".gitconfig"), "user.name").unwrap(),
        "Personal Developer"
    );
    assert_eq!(app.selected, Some(folder.clone()));
    app.removal = app.selected.clone();
    render(&mut app);
    app.remove().unwrap();
    assert!(app.store.scopes().unwrap().is_empty());
    assert!(folder.join(".gitconfig").exists());
}

#[test]
fn cancelled_and_stale_previews_do_not_write() {
    let (_temp, mut app, folder) = fixture();
    app.prepare().unwrap();
    app.preview = None;
    assert!(app.save().is_err());
    assert!(!app.store.global.exists());
    app.prepare().unwrap();
    std::fs::write(folder.join(".gitconfig"), "[user]\nname = External\n").unwrap();
    assert!(app.save().is_err());
    assert!(!app.store.global.exists());
    assert_eq!(
        crate::config::value(&folder.join(".gitconfig"), "user.name").unwrap(),
        "External"
    );
}

#[test]
fn editing_identity_preserves_explicitly_disabled_signing() {
    let (_temp, mut app, folder) = fixture();
    let file = folder.join(".gitconfig");
    std::fs::write(&file, "[commit]\ngpgSign = false\n").unwrap();
    app.select_folder(folder).unwrap();
    app.editor.name = "Changed".into();
    app.prepare().unwrap();
    app.save().unwrap();
    assert_eq!(
        crate::config::value(&file, "commit.gpgSign").unwrap(),
        "false"
    );
}

#[test]
fn existing_profile_loads_auth_and_preserves_extra_settings() {
    let (_temp, mut app, folder) = fixture();
    let file = folder.join(".gitconfig");
    std::fs::write(&file, "# Keep me\n[user]\nname = Existing\n[github]\nauthMode = app\nappId = 123\ninstallationId = 456\nprivateKey = /tmp/example.pem\n[commit]\ngpgSign = true\n").unwrap();
    app.select_folder(folder).unwrap();
    assert_eq!(app.editor.mode, 2);
    assert_eq!(app.editor.app_id, "123");
    assert_eq!(app.editor.installation, "456");
    assert_eq!(app.editor.key, "/tmp/example.pem");
    assert_eq!(app.editor.gpg_sign, Some(true));
    assert!(!app.is_dirty());
    render(&mut app);
    app.editor.mode = 1;
    app.editor.user = "personal-user".into();
    app.editor.ssh_key = "~/.ssh/id_ed25519_work".into();
    app.editor.signing_format = 1;
    app.editor.https_helper = true;
    assert!(app.is_dirty());
    render(&mut app);
    app.prepare().unwrap();
    app.save().unwrap();
    assert!(!app.is_dirty());
    assert_eq!(
        crate::config::value(&file, "github.authMode").unwrap(),
        "personal"
    );
    assert_eq!(
        crate::config::value(&file, "github.user").unwrap(),
        "personal-user"
    );
    assert_eq!(
        crate::config::value(&file, "commit.gpgSign").unwrap(),
        "true"
    );
    assert_eq!(crate::config::value(&file, "gpg.format").unwrap(), "ssh");
    assert_eq!(
        crate::config::value(&file, "core.sshCommand").unwrap(),
        "ssh -i '~/.ssh/id_ed25519_work' -o IdentitiesOnly=yes"
    );
    assert!(
        crate::config::value(&file, "credential.helper")
            .unwrap()
            .ends_with("gh auth git-credential")
    );
    assert!(std::fs::read_to_string(file).unwrap().contains("# Keep me"));
}

#[test]
fn desktop_installs_and_detects_gh_shim() {
    let (_temp, mut app, _folder) = fixture();
    assert_eq!(app.shim_state(), ShimState::Missing);
    app.install_shim(false).unwrap();
    assert_eq!(app.shim_state(), ShimState::Installed);
    assert!(app.shim_path().is_symlink());
    std::fs::remove_file(app.shim_path()).unwrap();
    std::fs::write(app.shim_path(), "existing-gh").unwrap();
    assert_eq!(app.shim_state(), ShimState::Conflict);
    app.replace_shim = true;
    render(&mut app);
    app.install_shim(true).unwrap();
    assert_eq!(app.shim_state(), ShimState::Installed);
}

#[test]
fn dirty_state_prompts_before_switching_profile() {
    let (_temp, mut app, _folder) = fixture();
    assert!(app.is_dirty());
    app.request_switch(PendingSwitch::NewProfile);
    assert!(app.pending_switch.is_some());
    render(&mut app);
    app.apply_switch(PendingSwitch::NewProfile);
    assert!(!app.is_dirty());
    assert!(app.editor.folder.is_empty());
}

#[test]
fn desktop_backup_and_restore_across_machines() {
    let (temp_a, mut app_a, _folder_a) = fixture();
    app_a.prepare().unwrap();
    app_a.save().unwrap();
    let backup_file = temp_a.path().join("bipolar-backup.json");
    app_a.export_backup(&backup_file).unwrap();
    assert!(backup_file.is_file());

    let temp_b = tempfile::tempdir().unwrap();
    let store_b = Store {
        global: temp_b.path().join(".gitconfig"),
        home: temp_b.path().to_path_buf(),
    };
    let mut app_b = Desktop::new(store_b);
    app_b.prepare_restore(&backup_file).unwrap();
    assert!(app_b.restore_preview.is_some());
    render(&mut app_b);
    app_b.apply_restore().unwrap();
    assert_eq!(app_b.scopes.len(), 1);
    assert_eq!(app_b.scopes[0].folder, temp_b.path().join("personal"));
    assert_eq!(app_b.scopes[0].name, "Personal Developer");
    assert_eq!(app_b.scopes[0].email, "personal@example.com");
}
