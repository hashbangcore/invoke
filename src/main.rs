use anyhow::Result;
use clap::{CommandFactory, Parser};
use clap_complete::CompleteEnv;
use invoke::actions;
use invoke::interface::{Cli, Command, ExtraCompletion};

fn main() -> Result<()> {
    CompleteEnv::with_factory(Cli::command).complete();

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
            return ExtraCompletion(shell);
        }
    }
}
