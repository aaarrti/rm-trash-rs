use anyhow::Result;
use clap::Parser;

use trash::app;
use trash::cli::Cli;
use trash::trash_adapter::SystemTrash;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let trash = SystemTrash;
    app::run(cli, &trash)
}
