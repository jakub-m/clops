use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cloudbar")]
#[command(about = "Cloudbar CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send a notification
    Notify {
        /// Message to send
        message: String,
    },
    /// Listen for incoming events
    Listen {
        /// Port to listen on
        #[arg(short, long, default_value_t = 8080)]
        port: u16,
    },
    /// List running processes
    Ps,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Notify { message } => {
            println!("notify: {message}");
        }
        Command::Listen { port } => {
            println!("listen on port {port}");
        }
        Command::Ps => {
            println!("ps");
        }
    }
}
