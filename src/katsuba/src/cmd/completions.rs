use std::io;

use clap::{Args, CommandFactory};
use clap_complete::{Generator, Shell};
use eyre::OptionExt;

use super::Command;
use crate::cli::Cli;

/// Writes a shell completion script to standard output.
#[derive(Debug, Args)]
pub struct Completions {
    /// The target shell. Defaults to the shell detected from the environment.
    #[clap(value_enum)]
    shell: Option<Shell>,
}

impl Command for Completions {
    fn handle(self) -> eyre::Result<()> {
        let shell = self.shell.or_else(Shell::from_env).ok_or_eyre(
            "could not detect the shell, specify it with `katsuba completions <SHELL>`",
        )?;

        let mut cmd = Cli::command().bin_name(env!("CARGO_BIN_NAME"));
        cmd.build();
        shell.try_generate(&cmd, &mut io::stdout().lock())?;
        Ok(())
    }
}
