use clap::{Parser, Subcommand};
use clap_complete::{self, Shell};

#[derive(Parser)]
#[command(
    name = "invoke",
    version,
    about = "Run and edit scripts",
    disable_help_flag = false,
    subcommand_required = true,
    arg_required_else_help = true
)]

pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Run script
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
