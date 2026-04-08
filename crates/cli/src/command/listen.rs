use std::net::SocketAddr;
use std::path::Path;
use std::process;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use chrono::Utc;
use clap::ValueEnum;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, UnixListener};

use super::icons;
use super::session_state::{SessionEntry, SessionMap};
use super::xbar;

// TODO this is contention, make it lock-less.
type Sessions = Arc<Mutex<SessionMap>>;

#[derive(Clone)]
struct AppState {
    sessions: Sessions,
    xbar_formatter: xbar::Formatter,
}

// TODO move SOCKPATH to settings
const LISTEN_SOCK_PATH: &str = "/tmp/clops_listen.sock";

const XBAR_FILTERS: &[xbar::EventFilter] = &[
    // xbar::EventFilter::new("UserPromptSubmit", "U"),
    // xbar::EventFilter::new("PreToolUse", "t"),
    xbar::EventFilter::new("PermissionRequest", icons::RADIOACTIVE),
    // xbar::EventFilter::new("PermissionDenied", "D"),
    // xbar::EventFilter::new("PostToolUse", "T"),
    // xbar::EventFilter::new("PostToolUseFailure", "!"),
    xbar::EventFilter::new("Notification", icons::WARNING),
    // xbar::EventFilter::new("SubagentStart", "a"),
    // xbar::EventFilter::new("SubagentStop", "x"),
    xbar::EventFilter::new("Stop", icons::CUSTOMS),
    // xbar::EventFilter::new("TeammateIdle", "I"),
    // xbar::EventFilter::new("TaskCompleted", "C"),
    // xbar::EventFilter::new("ConfigChange", "c"),
    // xbar::EventFilter::new("WorktreeCreate", "w"),
    // xbar::EventFilter::new("WorktreeRemove", "r"),
    // xbar::EventFilter::new("PreCompact", "z"),
];

async fn handle_xbar(State(state): State<AppState>) -> String {
    state.xbar_formatter.format(&state.sessions.lock().unwrap())
}

async fn handle_list(State(state): State<AppState>) -> String {
    let sessions = state.sessions.lock().unwrap();
    let mut out = String::new();
    for (session_id, entries) in sessions.iter_sessions() {
        out.push_str(session_id);
        out.push('\n');
        for entry in entries {
            out.push_str("  ");
            out.push_str(&serde_json::to_string(entry).unwrap_or_default());
            out.push('\n');
        }
    }
    out
}

async fn handle_remove(
    State(state): State<AppState>,
    AxumPath(session_id): AxumPath<String>,
) -> StatusCode {
    let mut sessions = state.sessions.lock().unwrap();
    if sessions.remove(&session_id) {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    }
}

#[derive(Clone, ValueEnum)]
pub enum SocketExists {
    /// Replace socket.
    Replace,
    /// Exit with error.
    Fail,
}

pub async fn run(on_socket_exists: SocketExists, port: u16, verbose: bool) {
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

    let state = AppState {
        sessions: Arc::new(Mutex::new(SessionMap::default())),
        xbar_formatter: xbar::Formatter::new(XBAR_FILTERS, 200),
    };

    let app = Router::new()
        .route("/xbar", get(handle_xbar))
        .route("/sessions", get(handle_list))
        .route("/sessions/{session_id}", delete(handle_remove))
        .with_state(state.clone());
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
                        let sessions = state.sessions.clone();
                        tokio::spawn(async move {
                            let mut buf = String::new();
                            if let Err(e) = stream.read_to_string(&mut buf).await {
                                eprintln!("read error: {e}");
                                return;
                            }
                            if verbose {
                                eprintln!("{buf}");
                            }
                            match clops_hooks::HookInput::from_str(&buf) {
                                Ok(hook) => {
                                    let session_id = hook.session_id().to_string();
                                    let event_name = hook.event_name();
                                    let summary = xbar::summarize(&hook);
                                    let tooltip = xbar::tooltip_for(&hook);
                                    eprintln!("{session_id}: {event_name}");
                                    let mut map = sessions.lock().unwrap();
                                    if matches!(hook, clops_hooks::HookInput::SessionEnd(_)) {
                                        map.remove(&session_id);
                                    } else {
                                        map.push_entry(session_id, SessionEntry {
                                            event_name,
                                            timestamp: Utc::now(),
                                            summary,
                                            tooltip,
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
