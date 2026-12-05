// new_server.rs
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Error};

use crate::new_connection::NewConnection;

/// This is used by laptop
pub async fn listen(addr: &str) -> Result<NewConnection<TcpStream>, Error> {
    let listener = TcpListener::bind(addr).await?;

    let (stream, _) = match listener.accept().await {
        Ok(connection) => connection,
        Err(err) => {
            eprintln!("Accept error: {err}");
            return Err(Error::ConnectionClosed);
        }
    };

    match accept_async(stream).await {
        Ok(ws_stream) => {
            let connection = NewConnection::new(ws_stream);
            return Ok(connection);
        }
        Err(err) => {
            eprintln!("WebSocket handshake failed: {err}");
            return Err(Error::ConnectionClosed);
        }
    }
}
