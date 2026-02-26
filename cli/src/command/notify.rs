use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;

// TODO move SOCK_PATH to settings
const SOCK_PATH: &str = "/tmp/claudebar.sock";

// TODO add ~/.config/cloudbar.json configuration that will specify if notify should fail or not, and where is the socket.
pub fn run() {
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .expect("failed to read stdin");
    buf.push('\n');

    let mut stream = UnixStream::connect(SOCK_PATH).expect("failed to connect to socket");
    stream
        .write_all(buf.as_bytes())
        .expect("failed to write to socket");
}
