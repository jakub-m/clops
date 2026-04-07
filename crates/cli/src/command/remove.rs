use std::io::{Read, Write};
use std::net::TcpStream;

pub fn run(port: u16, session_id: &str) {
    let addr = format!("127.0.0.1:{port}");
    let mut stream = match TcpStream::connect(&addr) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("failed to connect to {addr}: {e}");
            std::process::exit(1);
        }
    };

    let path = format!("/sessions/{session_id}");
    let request = format!("DELETE {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    if response.contains("404") {
        eprintln!("session not found: {session_id}");
        std::process::exit(1);
    }
}
