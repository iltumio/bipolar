//! Offline diagnostics. Only display known settings and never invoke credential helpers.
use crate::{
    auth,
    config::{self, ProfileValues, Store},
};
use anyhow::{Context, Result, ensure};
use std::{collections::HashSet, env, os::unix::fs::PermissionsExt, path::Path};

fn executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

fn check_launcher(store: &Store) -> Result<()> {
    let shim = store.home.join(".local/bin/gh");
    let current = env::current_exe()?.canonicalize()?;
    if !executable(Path::new(auth::GH)) {
        println!("Warning: {} is unavailable", auth::GH);
    }
    let resolved = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join("gh"))
        .find(|path| executable(path));
    let is_shim = |path: &Path| path.canonicalize().is_ok_and(|target| target == current);
    if let Some(path) = resolved.as_deref().filter(|path| is_shim(path)) {
        println!("Shim: active ({})", path.display());
    } else if is_shim(&shim) {
        println!("Shim: installed but shadowed or missing from PATH");
    } else if shim.symlink_metadata().is_ok() {
        println!("Shim: conflict at {}", shim.display());
    } else {
        println!("Shim: not installed (run bipolar install-gh to enable)");
    }
    Ok(())
}

pub fn run(store: &Store, path: &Path, global: Option<&Path>) -> Result<()> {
    let path = path
        .canonicalize()
        .with_context(|| format!("Cannot open {}", path.display()))?;
    ensure!(path.is_dir(), "Expected a repository or folder");
    println!("Global config: {}", store.global.display());
    let mut folders = HashSet::new();
    let scopes = store.scopes()?;
    for scope in &scopes {
        if !scope.file.is_file() {
            println!("Warning: Missing profile {}", scope.file.display());
        }
        if !folders.insert(scope.folder.canonicalize().unwrap_or(scope.folder.clone())) {
            println!("Warning: Multiple includes for {}", scope.folder.display());
        }
    }

    let repo = config::is_repository(&path, global)?;
    let scope = if repo {
        None
    } else {
        config::matching_scope_in(&scopes, &path)
    };
    let mut profile = ProfileValues::default();
    let mut signing = None;
    if let Some(scope) = scope {
        println!("Folder profile (outside Git): {}", scope.file.display());
        profile = ProfileValues::read(&scope.file)?;
        signing = config::profile_signing(&scope.file)?;
    } else {
        println!("Git settings for {}", path.display());
    }
    let effective = |key| config::effective_value(&path, global, key);
    let setting = |key| {
        let local = profile.get(key);
        if local.is_empty() {
            effective(key)
        } else {
            Ok(local.to_owned())
        }
    };
    let name = setting("user.name")?;
    let email = setting("user.email")?;
    println!("Identity: {name} <{email}>");
    if name.is_empty() || email.is_empty() {
        println!("Warning: incomplete Git identity");
    }
    let enabled = match signing {
        Some(flag) => flag,
        None => effective("commit.gpgSign")? == "true",
    };
    if enabled {
        let format = setting("gpg.format")?;
        println!(
            "Signing: enabled ({})",
            if format.is_empty() {
                "openpgp"
            } else {
                &format
            }
        );
        if format == "ssh" && setting("user.signingKey")?.is_empty() {
            println!("Warning: no user.signingKey configured for SSH");
        }
    } else {
        println!("Signing: disabled");
    }

    // Mirror the launcher's per-key fallback outside repositories.
    let github = |key| -> Result<String> {
        let value = effective(key)?;
        if value.is_empty() {
            Ok(profile.get(key).to_owned())
        } else {
            Ok(value)
        }
    };
    match github("github.authMode")?.as_str() {
        "" => println!("GitHub: inherited"),
        "personal" => {
            let user = github("github.user")?;
            println!("GitHub: personal ({user})");
            if user.is_empty() {
                println!("Warning: missing github.user");
            }
        }
        "app" => {
            println!("GitHub: app");
            if let Err(error) = auth::validate_app_profile(
                &github("github.appId")?,
                &github("github.installationId")?,
            ) {
                println!("Warning: {error}");
            }
            if !executable(&store.home.join(".local/bin/zyphe-gh-auth")) {
                println!("Warning: zyphe-gh-auth unavailable");
            }
        }
        _ => println!("Warning: unsupported github.authMode"),
    }
    check_launcher(store)
}
