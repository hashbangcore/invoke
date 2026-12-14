use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use walkdir::WalkDir;

pub fn store_path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("INVOKE_STORE") {
        Ok(PathBuf::from(path))
    } else if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        Ok(PathBuf::from(xdg).join("invoke"))
    } else {
        Ok(dirs::home_dir()
            .context("failed to locate the user's home directory")?
            .join(".config")
            .join("invoke"))
    }
}

pub fn find_store() -> Result<PathBuf> {
    let store = store_path()?;
    create_store(&store)?;
    Ok(store)
}

fn create_store(store: &Path) -> Result<()> {
    std::fs::create_dir_all(store)
        .with_context(|| format!("failed to create directory {}", store.display()))
}

pub fn select_script(script: &str) -> Result<PathBuf> {
    let path = find_store()?.join(script);

    if path.exists() {
        make_executable(&path)?;
    }

    Ok(path)
}

fn make_executable(path: &Path) -> Result<()> {
    let metadata = fs::metadata(path)?;
    let mut permissions = metadata.permissions();

    permissions.set_mode(permissions.mode() | 0o100);

    fs::set_permissions(path, permissions)?;

    Ok(())
}

pub fn list_store(path: &Path) -> Result<()> {
    println!(".");
    for entry in WalkDir::new(&path).min_depth(1).sort_by_file_name() {
        let entry = entry?;
        let depth = entry.depth();

        let prefix = "│   ".repeat(depth.saturating_sub(1));
        let connector = if is_last(&entry) {
            "└── "
        } else {
            "├── "
        };

        println!(
            "{}{}{}",
            prefix,
            connector,
            entry.file_name().to_string_lossy()
        );
    }
    println!("");

    Ok(())
}

fn is_last(entry: &walkdir::DirEntry) -> bool {
    let Some(parent) = entry.path().parent() else {
        return false;
    };

    let Ok(entries) = fs::read_dir(parent) else {
        return false;
    };

    let mut entries: Vec<_> = entries.flatten().collect();

    entries.sort_by_key(|e| e.file_name());

    entries.last().is_some_and(|e| e.path() == entry.path())
}
