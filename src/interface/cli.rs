use clap::{Parser, Subcommand};
use clap_complete::Shell;
use clap_complete::engine::ArgValueCompleter;

use super::completion;

#[derive(Parser)]
#[command(
    name = "invoke",
    version,
    about = env!("CARGO_PKG_DESCRIPTION"),
    subcommand_required = true,
    arg_required_else_help = true,
    propagate_version = true,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Select and execute scripts
    #[command(name = "script")]
    Script {
        /// Name of the script to execute
        #[arg(add = ArgValueCompleter::new(completion::store()))]
        script: String,

        /// Arguments passed to the script
        #[arg(num_args = 0.., trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// List available scripts
    List,
    /// Show script
    Show {
        /// Name of the script to show
        #[arg(add = ArgValueCompleter::new(completion::store()))]
        script: String,
    },

    /// Edit existing scripts
    Edit {
        /// Name of the script to edit
        #[arg(add = ArgValueCompleter::new(completion::store()))]
        script: String,
    },
    /// Move a script to another location
    Move {
        /// Name or path of the script to move
        #[arg(add = ArgValueCompleter::new(completion::store()))]
        source: String,
        /// Path where the script will be moved
        destination: String,
    },
    /// Remove scripts
    Remove {
        /// Name of the script to remove
        #[arg(add = ArgValueCompleter::new(completion::store()))]
        script: String,
    },
    /// Generate shell completion
    Completion { shell: Shell },
}
