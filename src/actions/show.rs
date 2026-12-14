use std::path::Path;

use anyhow::Result;

use super::util::select_script;

pub fn now(script: &str) -> Result<()> {
    show_script(&select_script(&script)?)
}

fn show_script(path: &Path) -> Result<()> {
    let metadata = std::fs::metadata(path)?;

    if metadata.is_file() {
        let content = std::fs::read_to_string(path)?;
        print!("{content}");
    }
    Ok(())
}
