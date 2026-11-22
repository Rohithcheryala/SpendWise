use tokio::{net::TcpListener, sync::mpsc};
use tokio_tungstenite::{accept_async, tungstenite::Error};

use crate::connection::Connection;

/// Start a WebSocket server and accept incoming connections.
pub async fn listen(address: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let listener = TcpListener::bind(address).await?;

    loop {
        let (stream, _addr) = listener.accept().await?;

        tokio::spawn(async move {
            match accept_async(stream).await {
                Ok(ws_stream) => {
                    let (outgoing_tx, outgoing_rx) = mpsc::channel(100);
                    let (incoming_tx, mut incoming_rx) = mpsc::channel(100);

                    let connection = Connection::new(ws_stream);

                    tokio::spawn(async move {
                        if let Err(err) = connection.run(outgoing_rx, incoming_tx).await {
                            eprintln!("Connection error: {err}");
                        }
                    });
                }
                Err(err) => {
                    eprintln!("WebSocket handshake failed: {err}");
                }
            }
        });
    }
}

pub fn main() {}
