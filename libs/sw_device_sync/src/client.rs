use tokio::{net::TcpStream, sync::mpsc};
use tokio_tungstenite::{MaybeTlsStream, connect_async, tungstenite::Error};

use crate::{SyncHandle, connection::Connection};

/// Connect to another device and start the messaging task.
pub async fn connect(address: &str) -> Result<SyncHandle, Error> {
    let connection = connect_inner(address).await?;

    let (outgoing_tx, outgoing_rx) = mpsc::channel(100);
    let (incoming_tx, incoming_rx) = mpsc::channel(100);

    tokio::spawn(async move {
        if let Err(err) = connection.run(outgoing_rx, incoming_tx).await {
            eprintln!("Connection error: {err}");
        }
    });

    Ok(SyncHandle {
        outgoing: outgoing_tx,
        incoming: incoming_rx,
    })
}

/// Establish an outgoing WebSocket connection to another device.
pub async fn connect_inner(address: &str) -> Result<Connection<MaybeTlsStream<TcpStream>>, Error> {
    let (ws_stream, _response) = connect_async(address).await?;

    Ok(Connection::new(ws_stream))
}

/* pub async fn run_client(addr: &str) -> Result<(), SyncError> {
    let (ws, _response) = connect_async(addr).await?;
    let (mut write, mut read) = ws.split();

    let mut interval = tokio::time::interval(std::time::Duration::from_secs(3));
    let mut interval_alive = tokio::time::interval(std::time::Duration::from_secs(1));
    let mut last_seen = Instant::now();
    let mut n = 0;

    loop {
        tokio::select! {
            incoming = recv(&mut read) => {
              match incoming {
                Ok(Some(msg)) => {println!("REPly - {msg:?}"); last_seen = Instant::now();},
                Ok(None) => {println!("RECVED NONE"); break;},
                Err(SyncError::BadMessage(e)) => {
                    eprintln!("ignoring invalid message: {e}"); // peer's bug, connection is fine
                    last_seen = Instant::now();
                }
                Err(e) => return Err(e.into()),
              }
            }
            _ = interval.tick() => {
                n += 1;
                if n < 5 {
                  println!("Sendign hi {n}");
                write.send(encode(&Msg::Echo("Hi".into()))).await?;
                  // break;
                }
                if n==5 {
                  write.send(encode(&Msg::Bye)).await?;
                }
            }
            _ = interval_alive.tick() => {
              if last_seen.elapsed() > Duration::from_secs(6) {
                  return Err(SyncError::Timeout.into());
              }
            }
        }
    }
    Ok(())
}
 */
