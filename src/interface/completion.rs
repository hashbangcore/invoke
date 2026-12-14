use anyhow::{Context, Result};
use clap::CommandFactory;
use clap_complete::Shell;
use clap_complete::engine::PathCompleter;
use clap_complete::env::Shells;

use super::Cli;
use crate::actions::util::store_path;

pub fn store() -> PathCompleter {
    match store_path() {
        Ok(store) => PathCompleter::any().current_dir(store),
        Err(_) => PathCompleter::any(),
    }
}

pub fn generate(shell: Shell) -> Result<()> {
    let cmd = Cli::command();
    let name = cmd.get_name().to_string();
    let bin = cmd.get_bin_name().unwrap_or(&name).to_string();
    let completer = std::env::current_exe()
        .context("failed to locate the invoke executable")?
        .to_string_lossy()
        .into_owned();

    let shells = Shells::builtins();
    let shell = shells
        .completer(&shell.to_string())
        .context("unsupported shell")?;

    shell
        .write_registration("COMPLETE", &name, &bin, &completer, &mut std::io::stdout())
        .context("failed to write completion script")
}
