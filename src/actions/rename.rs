use std::fs;
use std::path::Path;

use anyhow::Result;

use super::util::{find_store, select_script};

pub fn now(source: &str, destination: &str) -> Result<()> {
    move_script(&select_script(&source)?, &find_store()?.join(&destination))
}

fn move_script(source: &Path, destination: &Path) -> Result<()> {
    let metadata = std::fs::metadata(source)?;

    if metadata.is_dir() {
        fs::create_dir_all(&destination)?;
        fs::rename(&source, &destination)?;
    } else {
        fs::create_dir_all(&destination.parent().unwrap())?;
        fs::rename(&source, &destination)?;
        let _ = fs::remove_dir(source.parent().unwrap());
    }
    Ok(())
}
