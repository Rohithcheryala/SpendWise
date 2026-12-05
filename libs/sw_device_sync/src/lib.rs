pub mod client;
mod connection;
pub mod protocol;
pub mod server;

pub mod new_client;
pub mod new_connection;
pub mod new_server;

use serde::{Deserialize, Serialize};
use sw_core::category::GetAllCategoriesRequest;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

use crate::protocol::AppMessage;

pub struct Request {
    pub id: Uuid,
    pub payload: AppMessage,
}

pub struct Response {
    pub id: Uuid,
    pub payload: AppMessage,
}

pub struct SyncHandle {
    outgoing: mpsc::Sender<AppMessage>, // Should be AppMessage or Request {id: usize, context: AppMessage}
    incoming: mpsc::Receiver<AppMessage>,
}

impl SyncHandle {
    /// Send a message to the connected device.
    pub async fn send(
        &self,
        message: AppMessage,
    ) -> Result<(), mpsc::error::SendError<AppMessage>> {
        self.outgoing.send(message).await
    }

    /// Receive a message from the connected device.
    pub async fn recv(&mut self) -> Option<AppMessage> {
        self.incoming.recv().await
    }
}

// Connect to another device and start the messaging task.
// pub async fn connect(address: &str) -> Result<SyncHandle, Error> {
//     let connection = async move {
//         let (ws_stream, _response) = connect_async(address).await?;
//         Ok(Connection::new(ws_stream))
//     }
//     .await?;
//
//     let (outgoing_tx, outgoing_rx) = mpsc::channel(100);
//     let (incoming_tx, incoming_rx) = mpsc::channel(100);
//
//     tokio::spawn(async move {
//         if let Err(err) = connection.run(outgoing_rx, incoming_tx).await {
//             eprintln!("Connection error: {err}");
//         }
//     });
//
//     Ok(SyncHandle {
//         outgoing: outgoing_tx,
//         incoming: incoming_rx,
//     })
//
