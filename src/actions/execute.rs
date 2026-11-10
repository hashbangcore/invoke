use super::util::select_script;
use anyhow::{Context, Result};
use std::path::Path;

pub fn now(script: &str) -> Result<()> {
    execute(&select_script(&script)?)
}

fn execute(script: &Path) -> Result<()> {
    let status = std::process::Command::new(script)
        .status()
        .with_context(|| format!("script not found: {}", script.display()))?;

    if status.success() {
        Ok(())
    } else {
        std::process::exit(status.code().unwrap_or(1));
    }
}
