use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path;
use std::process;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::routing::get;
use chrono::{DateTime, Local, Utc};
use clap::ValueEnum;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, UnixListener};

// TODO move SOCKPATH to settings
const LISTEN_SOCK_PATH: &str = "/tmp/clops_listen.sock";

struct SessionEntry {
    event_name: &'static str,
    timestamp: DateTime<Utc>,
}

// TODO this is contenttion, make it lock less.
type Sessions = Arc<Mutex<HashMap<String, Vec<SessionEntry>>>>;

fn format_elapsed(from: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let delta = now.signed_duration_since(from);
    let total_secs = delta.num_seconds().max(0);

    if total_secs < 60 {
        return format!("{total_secs}s");
    }

    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;

    if hours >= 24 {
        return from.with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string();
    }

    if hours > 0 {
        format!("{hours}h{mins}m")
    } else {
        format!("{mins}m")
    }
}

async fn handle_ps(State(sessions): State<Sessions>) -> String {
    let sessions = sessions.lock().unwrap();
    if sessions.is_empty() {
        return "no sessions\n".to_string();
    }
    let now = Utc::now();
    let mut out = String::new();
    for (session_id, entries) in sessions.iter() {
        out.push_str(session_id);
        out.push('\n');
        for entry in entries {
            let elapsed = format_elapsed(entry.timestamp, now);
            out.push_str(&format!("  {} {}\n", entry.event_name, elapsed));
        }
    }
    out
}

fn session_xbar_status(entries: &[SessionEntry]) -> String {
    let last_event = entries.last().map(|e| e.event_name).unwrap_or("");

    // Base character from last event
    let base = match last_event {
        "Stop" => 'S',
        "PermissionRequest" => 'P',
        _ => '_',
    };

    let mut status = String::new();
    status.push(base);

    // If last event is Notification, add N
    if last_event == "Notification" {
        status.push('N');
    }

    // Count active subagents (starts minus stops, min 0)
    let starts = entries.iter().filter(|e| e.event_name == "SubagentStart").count();
    let stops = entries.iter().filter(|e| e.event_name == "SubagentStop").count();
    let active = starts.saturating_sub(stops);
    for _ in 0..active {
        status.push('A');
    }

    status
}

async fn handle_xbar(State(sessions): State<Sessions>) -> String {
    let sessions = sessions.lock().unwrap();
    if sessions.is_empty() {
        return String::new();
    }
    let statuses: Vec<String> = sessions.values().map(|entries| session_xbar_status(entries)).collect();
    statuses.join(" ")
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
