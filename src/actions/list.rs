use super::util::find_store;
use anyhow::Result;

pub fn now() -> Result<()> {
    for entry in std::fs::read_dir(find_store()?)? {
        let entry = entry?;
        let selection = entry.path();

        if selection.is_file() {
            if let Some(file) = selection.file_name() {
                println!("{}", file.to_string_lossy());
            }
        }
    }

    Ok(())
}
