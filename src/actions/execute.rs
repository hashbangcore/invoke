use super::util::snippet_path;
use anyhow::{Result, anyhow};
use std::path::Path;

pub fn now(script: &str) -> Result<()> {
    let path = snippet_path(&script);
    execute(&path)
}

fn execute(path: &Path) -> Result<()> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| anyhow!("failed to read script {}: {}", path.display(), e))?;
    let mut bash = std::process::Command::new("bash");
    bash.arg("-c").arg(&content);
    let status = bash.status()?;
    if status.success() {
        Ok(())
    } else {
        std::process::exit(status.code().unwrap_or(1));
    }
}
