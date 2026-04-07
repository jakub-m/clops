use std::io::{Read, Write};
use std::net::TcpStream;

pub fn run(port: u16) {
    let addr = format!("127.0.0.1:{port}");
    let mut stream = match TcpStream::connect(&addr) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("failed to connect to {addr}: {e}");
            std::process::exit(1);
        }
    };

    let request = format!("GET /xbar HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    // Strip HTTP headers — body starts after \r\n\r\n
    if let Some(pos) = response.find("\r\n\r\n") {
        print!("{}", &response[pos + 4..]);
    }
}
