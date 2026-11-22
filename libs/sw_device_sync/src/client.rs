use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Error};

use crate::connection::Connection;

/// Establish an outgoing WebSocket connection to another device.
pub async fn connect(address: &str) -> Result<Connection<MaybeTlsStream<TcpStream>>, Error> {
    let (ws_stream, _response) = connect_async(address).await?;

    Ok(Connection::new(ws_stream))
}

pub fn main() {}
