use tokio::{net::TcpListener, sync::mpsc};
use tokio_tungstenite::{accept_async, tungstenite::Error};

use crate::{SyncHandle, connection::Connection};

/// Start a WebSocket server and accept incoming connections.
pub async fn listen(address: &str) -> Result<SyncHandle, Error> {
    let listener = TcpListener::bind(address).await?;

    let (stream, _) = match listener.accept().await {
        Ok(connection) => connection,
        Err(err) => {
            eprintln!("Accept error: {err}");
            return Err(Error::ConnectionClosed);
        }
    };

    match accept_async(stream).await {
        Ok(ws_stream) => {
            let connection = Connection::new(ws_stream);

            let (outgoing_tx, outgoing_rx) = mpsc::channel(100);
            let (incoming_tx, incoming_rx) = mpsc::channel(100);

            let handle = SyncHandle {
                outgoing: outgoing_tx,
                incoming: incoming_rx,
            };

            tokio::spawn(async move {
                if let Err(err) = connection.run(outgoing_rx, incoming_tx).await {
                    eprintln!("Connection error: {err}");
                }
            });
            return Ok(handle);
        }
        Err(err) => {
            eprintln!("WebSocket handshake failed: {err}");
            return Err(Error::ConnectionClosed);
        }
    }
}

/* pub async fn run_server(addr: &str) -> Result<(), Box<SyncError>> {
    let listener = TcpListener::bind(addr)
        .await
        .map_err(|e| SyncError::Io(e))?;

    let mut current: Option<tokio::task::JoinHandle<()>> = None;
    loop {
        let (stream, _) = listener.accept().await.map_err(|e| SyncError::Io(e))?;

        if let Some(old) = current.take() {
            old.abort(); // drops the old socket, which closes it
        }

        current = Some(tokio::spawn(async move {
            if let Err(e) = accept_connection(stream).await {
                eprintln!("connection ended with error: {e}");
            }
        }));
    }
}

async fn accept_connection(stream: TcpStream) -> Result<(), SyncError> {
    let addr = stream.peer_addr().map_err(|e| SyncError::Io(e))?;
    // .expect("connected streams should have a peer address");
    println!("Peer address: {}", addr);

    let ws_stream = tokio_tungstenite::accept_async(stream)
        .await
        .map_err(|e| SyncError::Transport(e))?;
    // .expect("Error during the websocket handshake occurred");

    println!("New WebSocket connection: {}", addr);

    let (mut write, mut read) = ws_stream.split();
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(2));
    let mut n = 100;
    loop {
        tokio::select! {
            incoming = recv(&mut read) => {
              match incoming {
                Ok(Some(msg)) => {
                  match msg {
                    // Msg::Hello { device_name } => todo!(),
                    Msg::Echo(txt) =>{
                      write
                          .send(encode(&Msg::Echo(format!("REPLY - {}", txt))))
                          .await.map_err(|e| SyncError::Transport(e))?;
                    },
                    Msg::Bye => {
                      println!("Bye sent");
                      write.send(Message::Close(None)).await.map_err(|e| SyncError::Transport(e))?;
                      break;
                    },
                    Msg::Tick(n) => {
                      write
                          .send(encode(&Msg::Tock(n)))
                          .await.map_err(|e| SyncError::Transport(e))?;
                    },
                    _ => {}
                }
                },
                Ok(None) => {println!("RECVED NONE"); break;},
                Err(SyncError::BadMessage(e)) => {
                    eprintln!("ignoring invalid message: {e}"); // peer's bug, connection is fine
                }
                Err(e) => return Err(e)
              }
            }
            _ = interval.tick() => {
                n += 1;
                println!("Sending tick from server {n}");
                write.send(encode(&Msg::Tick(n))).await.map_err(|e| SyncError::Transport(e))?;
            }
        }
    }
    println!("connection closed");
    Ok(())
}
 */
