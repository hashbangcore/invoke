use anyhow::Result;
use clap::{CommandFactory, Parser};
use invoke::actions;
use invoke::interface::{Cli, Command};

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Script { script } => {
            return actions::execute::now(&script);
        }
        Command::List => {
            return actions::list::now();
        }
        Command::Edit { script } => {
            return actions::edit::now(&script);
        }
        Command::Completion { shell } => {
            let mut cmd = Cli::command();
            let bin_name = cmd.get_name().to_string();
            let mut buf = std::io::stdout();
            clap_complete::generate(shell, &mut cmd, bin_name, &mut buf);
            Ok(())
        }
    }
}
