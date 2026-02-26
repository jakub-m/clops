use std::path::Path;
use std::process;

use clap::ValueEnum;
use tokio::io::AsyncReadExt;
use tokio::net::UnixListener;

// TODO move SOCKPATH to settings
const SOCK_PATH: &str = "/tmp/claudebar.sock";

#[derive(Clone, ValueEnum)]
pub enum SocketExists {
    /// Replace socket.
    Replace,
    /// Exit with error.
    Fail,
}

pub async fn run(on_socket_exists: SocketExists) {
    let path = Path::new(SOCK_PATH);
    if path.exists() {
        match on_socket_exists {
            SocketExists::Replace => {
                std::fs::remove_file(path).expect("failed to remove stale socket");
            }
            SocketExists::Fail => {
                eprintln!("socket already exists: {SOCK_PATH}");
                process::exit(1);
            }
        }
    }

    let listener = UnixListener::bind(SOCK_PATH).expect("failed to bind socket");
    eprintln!("listening on {SOCK_PATH}");

    loop {
        tokio::select! {
            result = listener.accept() => {
                match result {
                    Ok((mut stream, _addr)) => {
                        tokio::spawn(async move {
                            let mut buf = String::new();
                            if let Err(e) = stream.read_to_string(&mut buf).await {
                                eprintln!("read error: {e}");
                                return;
                            }
                            match cloudbar_hooks::HookInput::from_str(&buf) {
                                Ok(hook) => println!("{hook:?}"),
                                Err(e) => eprintln!("parse error: {e}\nraw: {buf}"),
                            }
                        });
                    }
                    Err(e) => eprintln!("accept error: {e}"),
                }
            }
            _ = tokio::signal::ctrl_c() => {
                break;
            }
        }
    }

    let _ = std::fs::remove_file(path);
}
