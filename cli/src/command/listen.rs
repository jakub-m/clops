use std::io::Read;
use std::os::unix::net::UnixListener;
use std::path::Path;

const SOCK_PATH: &str = "/tmp/claudebar.sock";

pub fn run() {
    let path = Path::new(SOCK_PATH);
    if path.exists() {
        std::fs::remove_file(path).expect("failed to remove stale socket");
    }

    let listener = UnixListener::bind(SOCK_PATH).expect("failed to bind socket");
    println!("listening on {SOCK_PATH}");

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut buf = String::new();
                if let Err(e) = stream.read_to_string(&mut buf) {
                    eprintln!("read error: {e}");
                    continue;
                }
                println!("{buf}");
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }
}
