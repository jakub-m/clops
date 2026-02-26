use std::env;
use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::process;

// TODO move SOCK_PATH to settings
const SOCK_PATH: &str = "/tmp/claudebar_listen.sock";

fn log_to_file(path: &str, msg: &str) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{msg}");
    }
}

pub fn run() {
    let can_fail = env::var("CLOUDBAR_NOTIFY_CAN_FAIL").ok().as_deref() == Some("1");
    let log_file = env::var("CLOUDBAR_NOTIFY_LOG").ok();

    let mut buf = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut buf) {
        if let Some(ref path) = log_file {
            log_to_file(path, &format!("[notify] error reading stdin: {e}"));
        }
        if can_fail {
            process::exit(1);
        }
        return;
    }

    if let Some(ref path) = log_file {
        log_to_file(path, &format!("[notify] input: {buf}"));
    }

    buf.push('\n');

    let mut stream = match UnixStream::connect(SOCK_PATH) {
        Ok(s) => s,
        Err(e) => {
            if let Some(ref path) = log_file {
                log_to_file(
                    path,
                    &format!("[notify] error connecting to {SOCK_PATH}: {e}"),
                );
            }
            if can_fail {
                process::exit(1);
            }
            return;
        }
    };

    if let Err(e) = stream.write_all(buf.as_bytes()) {
        if let Some(ref path) = log_file {
            log_to_file(path, &format!("[notify] error writing to socket: {e}"));
        }
        if can_fail {
            process::exit(1);
        }
        return;
    }

    if let Some(ref path) = log_file {
        log_to_file(path, "[notify] ok");
    }
}
