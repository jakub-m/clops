mod command;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cloudbar")]
#[command(about = "cloudbar cli showing what's up with claude.")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send payload from a hook (a "message").
    Notify {},
    /// Listen on incoming messages.
    Listen {},
    /// List what's happening.
    Ps,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Notify {} => command::notify::run(),
        Command::Listen {} => command::listen::run(),
        Command::Ps => {}
    }
}
