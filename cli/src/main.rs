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
    Listen {
        /// What to do if socket already exists.
        #[arg(short = 'S', value_enum, default_value_t = command::listen::SocketExists::Fail)]
        on_conflict: command::listen::SocketExists,
    },
    /// List what's happening.
    Ps,
    /// Install cloudbar hooks for Claude (globally).
    Install,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Notify {} => command::notify::run(),
        Command::Listen { on_conflict } => command::listen::run(on_conflict),
        Command::Ps => {}
        Command::Install => {}
    }
}
