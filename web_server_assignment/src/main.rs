use std::net::TcpListener;
use web_server::handle_connection;

const ADDRESS: &str = "127.0.0.1:8080";

fn main() {
    let listener: TcpListener = TcpListener::bind(ADDRESS).expect("Failed to bind to address and port");

    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            eprintln!("Failed to connect stream");
            continue;
        };
        match handle_connection(stream) {
            Ok(_) => (),
            Err(e) => eprintln!("{e}"),
        };
    }
}