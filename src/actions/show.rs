use std::path::Path;

use anyhow::Result;

use super::util::{list_store, select_script};

pub fn now(script: &str) -> Result<()> {
    show_script(&select_script(&script)?)
}

fn show_script(path: &Path) -> Result<()> {
    let metadata = std::fs::metadata(path)?;

    if metadata.is_dir() {
        list_store(&path)?;
    } else {
        let content = std::fs::read_to_string(path)?;
        print!("{content}");
    }
    Ok(())
}
