use std::io::Read;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};

use clap::ValueEnum;

// TODO move SOCKPATH to settings
const SOCK_PATH: &str = "/tmp/claudebar.sock";

#[derive(Clone, ValueEnum)]
pub enum SocketExists {
    /// Replace socket.
    Replace,
    /// Exit with error.
    Fail,
}

static SHUTDOWN: AtomicBool = AtomicBool::new(false);

pub fn run(on_socket_exists: SocketExists) {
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
    listener
        .set_nonblocking(true)
        .expect("failed to set non-blocking");
    eprintln!("listening on {SOCK_PATH}");

    unsafe {
        libc::signal(libc::SIGTERM, handle_signal as libc::sighandler_t);
        libc::signal(libc::SIGINT, handle_signal as libc::sighandler_t);
    }

    for stream in listener.incoming() {
        if SHUTDOWN.load(Ordering::Relaxed) {
            break;
        }
        match stream {
            Ok(mut stream) => {
                let mut buf = String::new();
                if let Err(e) = stream.read_to_string(&mut buf) {
                    eprintln!("read error: {e}");
                    continue;
                }
                match cloudbar_hooks::HookInput::from_str(&buf) {
                    Ok(hook) => println!("{hook:?}"),
                    Err(e) => eprintln!("parse error: {e}\nraw: {buf}"),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }

    let _ = std::fs::remove_file(path);
}

extern "C" fn handle_signal(_sig: libc::c_int) {
    SHUTDOWN.store(true, Ordering::Relaxed);
}
