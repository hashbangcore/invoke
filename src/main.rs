use anyhow::Result;
use clap::{CommandFactory, Parser};
use clap_complete::CompleteEnv;

use invoke_cli::actions;
use invoke_cli::interface::{Cli, Command, ExtraCompletion};

fn main() -> Result<()> {
    CompleteEnv::with_factory(Cli::command).complete();

    let cli = Cli::parse();
    match cli.command {
        Command::Script { script, args } => {
            return actions::execute::now(&script, &args);
        }
        Command::List => {
            return actions::list::now();
        }
        Command::Show { script } => {
            return actions::show::now(&script);
        }
        Command::Edit { script } => {
            return actions::edit::now(&script);
        }
        Command::Move {
            source,
            destination,
        } => {
            return actions::rename::now(&source, &destination);
        }
        Command::Remove { script } => {
            return actions::remove::now(&script);
        }
        Command::Completion { shell } => {
            return ExtraCompletion(shell);
        }
    }
}
