use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path;
use std::process;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::routing::get;
use chrono::Utc;
use clap::ValueEnum;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, UnixListener};

use super::session_state::{SessionEntry, SessionMap, format_ps, format_xbar};

// TODO this is contention, make it lock-less.
type Sessions = Arc<Mutex<SessionMap>>;

// TODO move SOCKPATH to settings
const LISTEN_SOCK_PATH: &str = "/tmp/clops_listen.sock";

async fn handle_ps(State(sessions): State<Sessions>) -> String {
    let sessions = sessions.lock().unwrap();
    format_ps(&sessions)
}

async fn handle_xbar(State(sessions): State<Sessions>) -> String {
    let sessions = sessions.lock().unwrap();
    format_xbar(&sessions)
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

    let sock_listener = UnixListener::bind(LISTEN_SOCK_PATH).expect("failed to bind socket");
    eprintln!("listening on {LISTEN_SOCK_PATH}");

    let sessions: Sessions = Arc::new(Mutex::new(HashMap::new()));

    let app = Router::new()
        .route("/ps", get(handle_ps))
        .route("/xbar", get(handle_xbar))
        .with_state(sessions.clone());
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let tcp_listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind HTTP server");
    eprintln!("http server on http://{addr}");

    let http_server = axum::serve(tcp_listener, app).into_future();
    tokio::pin!(http_server);

    loop {
        tokio::select! {
            result = sock_listener.accept() => {
                match result {
                    Ok((mut stream, _addr)) => {
                        eprintln!("accepted sock listener");
                        let sessions = sessions.clone();
                        tokio::spawn(async move {
                            let mut buf = String::new();
                            if let Err(e) = stream.read_to_string(&mut buf).await {
                                eprintln!("read error: {e}");
                                return;
                            }
                            eprintln!("got some input");
                            match clops_hooks::HookInput::from_str(&buf) {
                                Ok(hook) => {
                                    let session_id = hook.session_id().to_string();
                                    let event_name = hook.event_name();
                                    eprintln!("{session_id}: {event_name}");
                                    let mut map = sessions.lock().unwrap();
                                    if matches!(hook, clops_hooks::HookInput::SessionEnd(_)) {
                                        map.remove(&session_id);
                                    } else {
                                        map.entry(session_id)
                                            .or_default()
                                            .push(SessionEntry {
                                                event_name,
                                                timestamp: Utc::now(),
                                            });
                                    }
                                }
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
