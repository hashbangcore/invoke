use std::path::Path;

use anyhow::Result;

use super::util::select_script;

pub fn now(script: &str) -> Result<()> {
    remove_script(&select_script(&script)?)
}

fn remove_script(path: &Path) -> Result<()> {
    let metadata = std::fs::metadata(path)?;

    if metadata.is_dir() {
        std::fs::remove_dir_all(path)?;
    } else {
        std::fs::remove_file(path)?;
    }
    Ok(())
}
