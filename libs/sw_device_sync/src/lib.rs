mod client;
mod connection;
mod server;

use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::{Error, Message};

pub struct SyncHandle {
    outgoing: mpsc::Sender<Message>,
    incoming: mpsc::Receiver<Message>,
}

impl SyncHandle {
    /// Send a message to the connected device.
    pub async fn send(&self, message: Message) -> Result<(), mpsc::error::SendError<Message>> {
        self.outgoing.send(message).await
    }

    /// Receive a message from the connected device.
    pub async fn recv(&mut self) -> Option<Message> {
        self.incoming.recv().await
    }
}

/// Connect to another device and start the messaging task.
pub async fn connect(address: &str) -> Result<SyncHandle, Error> {
    let connection = client::connect(address).await?;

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
