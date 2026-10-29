use std::path::PathBuf;

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .expect("could not determine home directory")
                .join(".config")
        })
        .join("invoke")
}

pub fn snippet_path(name: &str) -> PathBuf {
    config_home().join("scripts").join(name)
}
