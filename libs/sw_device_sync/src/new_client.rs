// new_client.rs
use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, connect_async, tungstenite::Error};

use crate::new_connection::NewConnection;

/// This is used by phone
pub async fn connect(addr: &str) -> Result<NewConnection<MaybeTlsStream<TcpStream>>, Error> {
    let res = connect_async(addr).await?;
    let connection = NewConnection::new(res.0);
    Ok(connection)
}
