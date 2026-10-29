use super::util::snippet_path;
use anyhow::{Result, anyhow};
use std::path::Path;

pub fn now(snippet: &str) -> Result<()> {
    let path = snippet_path(&snippet);
    edit_snippet(&path)
}

fn edit_snippet(path: &Path) -> Result<()> {
    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .or_else(|_| std::env::var("VIM"))
        .or_else(|_| std::env::var("NEOVIM"))
        .or_else(|_| std::env::var("VI"))
        .or_else(|_| std::env::var("nano"))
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
