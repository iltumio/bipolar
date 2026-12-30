use bipolar::config::{Store, value};
use std::{fs, path::Path, process::Command};
use tempfile::TempDir;

fn fixture() -> (TempDir, Store) {
    let temp = TempDir::new().unwrap();
    let store = Store {
        global: temp.path().join("global.gitconfig"),
        home: temp.path().to_path_buf(),
    };
    (temp, store)
}
fn changes(name: &str) -> Vec<(String, Option<String>)> {
    vec![("user.name".into(), Some(name.into()))]
}
fn git(path: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
fn effective(store: &Store, repo: &Path, key: &str) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["config", "--get", key])
        .env("GIT_CONFIG_GLOBAL", &store.global)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn registration_is_idempotent_and_repositories_inherit_it() {
    let (temp, store) = fixture();
    let folder = temp.path().join("personal projects");
    fs::create_dir(&folder).unwrap();
    let plan = store.plan(&folder, &changes("Personal")).unwrap();
    assert!(!store.global.exists());
    assert!(!folder.join(".gitconfig").exists());
    store.apply(&plan).unwrap();
    let original = fs::read(&store.global).unwrap();
    store
        .apply(&store.plan(&folder, &changes("Personal")).unwrap())
        .unwrap();
    assert_eq!(original, fs::read(&store.global).unwrap());
    assert_eq!(store.scopes().unwrap().len(), 1);
    let repo = folder.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init"]);
    assert_eq!(effective(&store, &repo, "user.name"), "Personal");
}

#[test]
fn existing_tilde_includes_are_reused_and_unknown_settings_survive() {
    let (temp, store) = fixture();
    let folder = temp.path().join("work");
    fs::create_dir(&folder).unwrap();
    fs::write(&store.global, "# keep this comment\n[alias]\n  hi = status\n[includeIf \"gitdir:~/work/\"]\n  path = ~/work/.gitconfig\n").unwrap();
    fs::write(
        folder.join(".gitconfig"),
        "# profile comment\n[user]\n name = Old\n[custom]\n value = untouched\n",
    )
    .unwrap();
    let original = fs::read(&store.global).unwrap();
    let plan = store.plan(&folder, &changes("New")).unwrap();
    let backups = store.apply(&plan).unwrap();
    assert_eq!(backups.len(), 2);
    assert_eq!(original, fs::read(&store.global).unwrap());
    let profile = folder.join(".gitconfig");
    assert_eq!(value(&profile, "custom.value").unwrap(), "untouched");
    assert_eq!(value(&profile, "user.name").unwrap(), "New");
    assert!(
        fs::read_to_string(profile)
            .unwrap()
            .contains("# profile comment")
    );
}

#[test]
fn remove_only_unregisters_the_include_and_creates_backup() {
    let (temp, store) = fixture();
    let folder = temp.path().join("work");
    fs::create_dir(&folder).unwrap();
    store
        .apply(&store.plan(&folder, &changes("Work")).unwrap())
        .unwrap();
    let profile = fs::read(folder.join(".gitconfig")).unwrap();
    let backups = store.remove(&folder).unwrap();
    assert_eq!(backups.len(), 1);
    assert!(backups[0].exists());
    assert!(store.scopes().unwrap().is_empty());
    assert_eq!(profile, fs::read(folder.join(".gitconfig")).unwrap());
}

#[test]
fn stale_preview_never_overwrites_external_edits() {
    let (temp, store) = fixture();
    let folder = temp.path().join("work");
    fs::create_dir(&folder).unwrap();
    let plan = store.plan(&folder, &changes("Work")).unwrap();
    fs::write(&store.global, "[user]\n name = External\n").unwrap();
    assert!(store.apply(&plan).is_err());
    assert!(!folder.join(".gitconfig").exists());
    assert_eq!(value(&store.global, "user.name").unwrap(), "External");
}

#[test]
fn malformed_config_is_never_overwritten() {
    let (temp, store) = fixture();
    let folder = temp.path().join("work");
    fs::create_dir(&folder).unwrap();
    fs::write(&store.global, "[broken\n").unwrap();
    assert!(store.plan(&folder, &changes("Work")).is_err());
    assert_eq!(fs::read_to_string(&store.global).unwrap(), "[broken\n");
}

#[test]
fn symlinked_profiles_keep_the_symlink() {
    let (temp, store) = fixture();
    let folder = temp.path().join("work");
    fs::create_dir(&folder).unwrap();
    let target = temp.path().join("dotfiles.gitconfig");
    fs::write(&target, "[user]\n name = Original\n").unwrap();
    std::os::unix::fs::symlink(&target, folder.join(".gitconfig")).unwrap();
    store
        .apply(&store.plan(&folder, &changes("Updated")).unwrap())
        .unwrap();
    assert!(folder.join(".gitconfig").is_symlink());
    assert_eq!(value(&target, "user.name").unwrap(), "Updated");
}

#[test]
fn scoped_repository_and_its_external_worktree_inherit_main_gitdir_identity() {
    let (temp, store) = fixture();
    let folder = temp.path().join("work");
    fs::create_dir(&folder).unwrap();
    store
        .apply(&store.plan(&folder, &changes("Work")).unwrap())
        .unwrap();
    let repo = folder.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init"]);
    git(
        &repo,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "--allow-empty",
            "-m",
            "Initial",
        ],
    );
    let worktree = temp.path().join("external-worktree");
    git(
        &repo,
        &["worktree", "add", "-b", "topic", worktree.to_str().unwrap()],
    );
    assert_eq!(effective(&store, &worktree, "user.name"), "Work");
}

#[test]
fn unsafe_globs_and_ambiguous_include_duplicates_are_rejected() {
    let (temp, store) = fixture();
    let folder = temp.path().join("work[1]");
    fs::create_dir(&folder).unwrap();
    assert!(store.plan(&folder, &changes("Work")).is_err());
    let normal = temp.path().join("work");
    fs::create_dir(&normal).unwrap();
    fs::write(
        &store.global,
        format!(
            "[includeIf \"gitdir:{}/\"]\n path = a\n path = b\n",
            normal.display()
        ),
    )
    .unwrap();
    assert!(store.plan(&normal, &changes("Work")).is_err());
}

#[test]
fn nested_scope_precedence_is_automatic_even_when_parent_added_after_child() {
    let (temp, store) = fixture();
    let parent = temp.path().join("work");
    let child = parent.join("special");
    fs::create_dir_all(&child).unwrap();
    // Register child first, then parent: Store::plan automatically places parent before child.
    store
        .apply(&store.plan(&child, &changes("Child")).unwrap())
        .unwrap();
    store
        .apply(&store.plan(&parent, &changes("Parent")).unwrap())
        .unwrap();
    let child_repo = child.join("repo");
    fs::create_dir(&child_repo).unwrap();
    git(&child_repo, &["init"]);
    assert_eq!(effective(&store, &child_repo, "user.name"), "Child");

    let parent_repo = parent.join("other-repo");
    fs::create_dir(&parent_repo).unwrap();
    git(&parent_repo, &["init"]);
    assert_eq!(effective(&store, &parent_repo, "user.name"), "Parent");
}

#[test]
fn missing_profile_does_not_replace_a_good_backup() {
    let (temp, store) = fixture();
    let bundle = temp.path().join("backup.json");
    fs::write(&bundle, "old backup").unwrap();
    fs::write(
        &store.global,
        "[includeIf \"gitdir:~/work/\"]\npath = missing.gitconfig\n",
    )
    .unwrap();
    let error = store.export_backup(&bundle).unwrap_err();
    assert!(error.to_string().contains("missing.gitconfig"));
    assert_eq!(fs::read_to_string(bundle).unwrap(), "old backup");
}

#[test]
fn failed_restore_reverts_updated_and_new_profiles() {
    let (temp, store) = fixture();
    let root = temp.path();
    let bundle = root.join("backup.json");
    fs::write(
        &bundle,
        r#"{"version":1,"source_home":"/demo","profiles":[
        {"folder":"~/one","file":"~/one/.gitconfig","config_content":"[user]\nname = Changed\n"},
        {"folder":"~/two","file":"~/two/.gitconfig","config_content":"[user]\nname = New\n"},
        {"folder":"~/blocked","file":"~/shared/config","config_content":"[user]\nname = Third\n"}
    ]}"#,
    )
    .unwrap();
    fs::create_dir(root.join("one")).unwrap();
    fs::write(root.join("one/.gitconfig"), "[user]\nname = Original\n").unwrap();
    let plan = store.plan_restore(&bundle).unwrap();
    fs::write(root.join("blocked"), "occupied").unwrap();
    assert!(store.apply_restore(&plan).is_err());
    assert_eq!(
        fs::read_to_string(root.join("one/.gitconfig")).unwrap(),
        "[user]\nname = Original\n"
    );
    assert!(!root.join("two/.gitconfig").exists());
    assert!(!store.global.exists());
}

#[test]
fn restore_keeps_every_safety_copy_in_a_shared_directory() {
    let (temp, store) = fixture();
    let mut global = String::new();
    for i in 0..6 {
        global.push_str(&format!(
            "[includeIf \"gitdir:~/project{i}/\"]\npath = profile{i}\n"
        ));
        fs::write(
            temp.path().join(format!("profile{i}")),
            "[user]\nname = Saved\n",
        )
        .unwrap();
    }
    fs::write(&store.global, global).unwrap();
    let bundle = temp.path().join("backup.json");
    store.export_backup(&bundle).unwrap();
    for i in 0..6 {
        fs::write(
            temp.path().join(format!("profile{i}")),
            format!("[user]\nname = Current{i}\n"),
        )
        .unwrap();
    }
    let backups = store
        .apply_restore(&store.plan_restore(&bundle).unwrap())
        .unwrap();
    assert_eq!(backups.len(), 6);
    for (i, path) in backups.iter().enumerate() {
        assert_eq!(
            fs::read_to_string(path).unwrap(),
            format!("[user]\nname = Current{i}\n")
        );
    }
}

#[test]
fn restore_rolls_back_after_a_late_rename_failure() {
    let (temp, store) = fixture();
    let root = temp.path();
    let bundle = root.join("backup.json");
    // Creating the third folder makes its planned file path a directory.
    fs::write(
        &bundle,
        r#"{"version":1,"source_home":"/demo","profiles":[
        {"folder":"~/one","file":"~/first","config_content":"[user]\nname = Changed\n"},
        {"folder":"~/two","file":"~/second","config_content":"[user]\nname = New\n"},
        {"folder":"~/three","file":"~/three","config_content":"[user]\nname = Third\n"}
    ]}"#,
    )
    .unwrap();
    fs::write(root.join("first"), "[user]\nname = Original\n").unwrap();
    let plan = store.plan_restore(&bundle).unwrap();
    let error = store.apply_restore(&plan).unwrap_err();
    assert!(error.to_string().contains("rolled back"));
    assert_eq!(
        fs::read_to_string(root.join("first")).unwrap(),
        "[user]\nname = Original\n"
    );
    assert!(!root.join("second").exists());
    assert!(!store.global.exists());
}

#[test]
fn adding_a_parent_preserves_all_child_includes_in_order() {
    let (temp, store) = fixture();
    let parent = temp.path().join("work");
    let child = parent.join("team");
    fs::create_dir_all(&child).unwrap();
    git(&child, &["init"]);
    fs::write(
        temp.path().join("first"),
        "[user]\nname = Team\nemail = old@example.com\n",
    )
    .unwrap();
    fs::write(
        temp.path().join("second"),
        "[user]\nemail = team@example.com\n",
    )
    .unwrap();
    let global = format!(
        "[includeIf \"gitdir:{}/\"]\npath = first\npath = second\n",
        child.display()
    );
    fs::write(&store.global, &global).unwrap();
    store
        .apply(&store.plan(&parent, &changes("Parent")).unwrap())
        .unwrap();
    assert_eq!(effective(&store, &child, "user.name"), "Team");
    assert_eq!(effective(&store, &child, "user.email"), "team@example.com");
    assert_eq!(store.scopes().unwrap().len(), 3);

    let bundle = temp.path().join("backup.json");
    fs::write(
        &bundle,
        r#"{"version":1,"source_home":"/demo","profiles":[
        {"folder":"~/work","file":"~/work/.gitconfig","config_content":"[user]\nname = Parent\n"}
    ]}"#,
    )
    .unwrap();
    fs::write(&store.global, global).unwrap();
    store
        .apply_restore(&store.plan_restore(&bundle).unwrap())
        .unwrap();
    assert_eq!(effective(&store, &child, "user.name"), "Team");
    assert_eq!(effective(&store, &child, "user.email"), "team@example.com");
}
