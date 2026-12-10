//! Demo Async & Tokio — Latihan Minggu 6
//! Mengambil: async/await, Future, dan Tokio runtime

use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("========================================");
    println!("   ⚡ DEMO ASYNC & TOKIO");
    println!("========================================");

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Server berjalan di http://127.0.0.1:8080");
    println!("Tekan Ctrl+C untuk berhenti\n");

    loop {
        let (mut socket, _) = listener.accept().await?;

        tokio::spawn(async move {
            let mut buf = [0; 1024];

            match socket.read(&mut buf).await {
                Ok(_) => {
                    let response =
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 13\r\n\r\nHello, World!";
                    if let Err(e) = socket.write_all(response.as_bytes()).await {
                        eprintln!("Gagal mengirim respons: {}", e);
                    }
                }
                Err(e) => {
                    eprintln!("Gagal membaca dari socket: {}", e);
                }
            }
        });
    }
}