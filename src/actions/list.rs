use std::fs;

use anyhow::Result;
use walkdir::WalkDir;

use super::util::find_store;

pub fn now() -> Result<()> {
    list_store()
}

fn list_store() -> Result<()> {
    let root = find_store()?;

    println!(".");
    for entry in WalkDir::new(root).min_depth(1).sort_by_file_name() {
        let entry = entry?;
        let depth = entry.depth();

        let prefix = "│   ".repeat(depth.saturating_sub(1));
        let connector = if is_last(&entry) {
            "└── "
        } else {
            "├── "
        };

        println!(
            "{}{}{}",
            prefix,
            connector,
            entry.file_name().to_string_lossy()
        );
    }
    println!("");

    Ok(())
}

fn is_last(entry: &walkdir::DirEntry) -> bool {
    let Some(parent) = entry.path().parent() else {
        return false;
    };

    let Ok(entries) = fs::read_dir(parent) else {
        return false;
    };

    let mut entries: Vec<_> = entries.flatten().collect();

    entries.sort_by_key(|e| e.file_name());

    entries.last().is_some_and(|e| e.path() == entry.path())
}
