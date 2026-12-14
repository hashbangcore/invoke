use std::path::Path;

use anyhow::{Result, anyhow};

use super::util::select_script;

pub fn now(script: &str) -> Result<()> {
    edit_script(&select_script(&script)?)
}

fn edit_script(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }

    let editor = std::env::var("EDITOR")
        .or_else(|_| std::env::var("VISUAL"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow!("no editor configured; set $VISUAL or $EDITOR"))?;
    let mut cmd = std::process::Command::new(editor);
    cmd.arg(path);
    let status = cmd.status()?;
    if status.success() {
        Ok(())
    } else {
        std::process::exit(status.code().unwrap_or(1));
    }
}
