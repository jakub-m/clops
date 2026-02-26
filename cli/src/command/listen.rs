use std::net::SocketAddr;
use std::path::Path;
use std::process;

use axum::Router;
use axum::routing::get;
use clap::ValueEnum;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, UnixListener};

// TODO move SOCKPATH to settings
const LISTEN_SOCK_PATH: &str = "/tmp/claudebar_listen.sock";

async fn handle_ps() -> &'static str {
    "hello"
}

#[derive(Clone, ValueEnum)]
pub enum SocketExists {
    /// Replace socket.
    Replace,
    /// Exit with error.
    Fail,
}

pub async fn run(on_socket_exists: SocketExists, port: u16) {
    let listen_sock_path = Path::new(LISTEN_SOCK_PATH);
    if listen_sock_path.exists() {
        match on_socket_exists {
            SocketExists::Replace => {
                std::fs::remove_file(listen_sock_path).expect("failed to remove stale socket");
            }
            SocketExists::Fail => {
                eprintln!("socket already exists: {LISTEN_SOCK_PATH}");
                process::exit(1);
            }
        }
    }

    let listener = UnixListener::bind(LISTEN_SOCK_PATH).expect("failed to bind socket");
    eprintln!("listening on {LISTEN_SOCK_PATH}");

    let app = Router::new().route("/ps", get(handle_ps));
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let tcp_listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind HTTP server");
    eprintln!("http server on http://{addr}");

    let http_server = axum::serve(tcp_listener, app).into_future();
    tokio::pin!(http_server);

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
            result = &mut *http_server => {
                if let Err(e) = result {
                    eprintln!("http server error: {e}");
                }
                break;
            }
            _ = tokio::signal::ctrl_c() => {
                break;
            }
        }
    }

    let _ = std::fs::remove_file(listen_sock_path);
}
