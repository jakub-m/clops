mod command;

use std::path::PathBuf;

use clap::{Parser, Subcommand};

const DEFAULT_PORT: u16 = 8009;

#[derive(Parser)]
#[command(name = "clops")]
#[command(about = "clops cli showing what's up with claude.")]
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
        /// HTTP server port.
        #[arg(short = 'p', long = "port", default_value_t = DEFAULT_PORT)]
        port: u16,
        /// Print full event payloads.
        #[arg(short = 'v')]
        verbose: bool,
    },
    /// List active session IDs.
    List {
        /// HTTP server port.
        #[arg(short = 'p', long = "port", default_value_t = DEFAULT_PORT)]
        port: u16,
    },
    /// Remove a session by ID.
    Remove {
        /// Session ID to remove.
        session_id: String,
        /// HTTP server port.
        #[arg(short = 'p', long = "port", default_value_t = DEFAULT_PORT)]
        port: u16,
    },
    /// Install clops notify hook into Claude settings for all known hook events.
    Install {
        /// Path to Claude settings file.
        #[arg(short = 's', long = "claude-settings", default_value_os_t = default_claude_settings())]
        claude_settings: PathBuf,
    },
}

fn default_claude_settings() -> PathBuf {
    PathBuf::from(".claude/settings.local.json")
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Notify {} => command::notify::run(),
        Command::Listen { on_conflict, port, verbose } => command::listen::run(on_conflict, port, verbose).await,
        Command::List { port } => command::list::run(port),
        Command::Remove { session_id, port } => command::remove::run(port, &session_id),
        Command::Install { claude_settings } => command::install::run(&claude_settings),
    }
}
