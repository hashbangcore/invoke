use anyhow::{Context, Result};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub fn find_store() -> Result<PathBuf> {
    let store = if let Some(path) = std::env::var_os("INVOKE_STORE") {
        PathBuf::from(path)
    } else if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        PathBuf::from(xdg).join("invoke")
    } else {
        dirs::home_dir()
            .context("failed to locate the user's home directory")?
            .join(".config")
            .join("invoke")
    };

    create_store(&store)?;
    Ok(store)
}

fn create_store(store: &Path) -> Result<()> {
    std::fs::create_dir_all(store)
        .with_context(|| format!("failed to create directory {}", store.display()))
}

pub fn select_script(script: &str) -> Result<PathBuf> {
    let path = find_store()?.join(script);

    make_executable(&path).with_context(|| format!("script not found: {}", path.display()))?;

    Ok(path)
}

fn make_executable(path: &Path) -> Result<()> {
    let metadata = fs::metadata(path)?;
    let mut permissions = metadata.permissions();

    permissions.set_mode(permissions.mode() | 0o100);

    fs::set_permissions(path, permissions)?;

    Ok(())
}
