use std::fs;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::mpsc;

use web_server::{handle_connection, ServerConfig};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // Load config
    let config_text = fs::read_to_string("config.json")
        .expect("Could not read config.json");

    let config: ServerConfig =
        serde_json::from_str(&config_text).expect("Invalid config.json");

    let config = Arc::new(config);

    let listener = TcpListener::bind(&config.address).await?;
    println!("Server running on {}", config.address);

    // Channel for distributing work
    let (tx, mut rx) = mpsc::channel(100);

    // Worker tasks
    for _ in 0..4 {
        let mut rx = rx.clone();
        let config = Arc::clone(&config);

        tokio::spawn(async move {
            while let Some(stream) = rx.recv().await {
                let _ = handle_connection(stream, Arc::clone(&config)).await;
            }
        });
    }

    // Accept loop
    loop {
        let (stream, _) = listener.accept().await?;
        tx.send(stream).await.unwrap();
    }
}
