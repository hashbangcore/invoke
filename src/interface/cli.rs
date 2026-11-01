use clap::{Parser, Subcommand};
use clap_complete::{self, Shell};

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
    /// Select script
    #[command(name = "script")]
    Script {
        /// Name of the script
        script: String,
    },
    /// List scripts
    List,
    /// Edit a script
    Edit {
        /// Name of the script
        script: String,
    },
    /// Generate shell completion
    Completion { shell: Shell },
}
