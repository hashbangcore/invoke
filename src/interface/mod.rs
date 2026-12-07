mod cli;
mod completion;

pub use cli::{Cli, Command};
pub use completion::generate as ExtraCompletion;
