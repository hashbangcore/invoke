use std::path::Path;

use anyhow::{Context, Result};

use super::util::select_script;

pub fn now(script: &str, args: &Vec<String>) -> Result<()> {
    execute(&select_script(&script)?, &args)
}

fn execute(script: &Path, args: &Vec<String>) -> Result<()> {
    let status = std::process::Command::new(script)
        .args(args)
        .status()
        .with_context(|| format!("script not found: {}", script.display()))?;

    if status.success() {
        Ok(())
    } else {
        std::process::exit(status.code().unwrap_or(1));
    }
}
