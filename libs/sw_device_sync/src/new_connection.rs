// new_connection.rs
use futures_util::{SinkExt, StreamExt};
use std::{collections::HashMap, error::Error, sync::Arc};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{Mutex, mpsc, oneshot},
};
use tokio_tungstenite::{WebSocketStream, tungstenite};
use uuid::Uuid;

use crate::protocol::{AppRequest, AppResponse, UuidString, WireMessage};

#[derive(Clone)]
pub struct NewConnection {
    outgoing: mpsc::Sender<WireMessage>,
    pending: Arc<Mutex<HashMap<UuidString, oneshot::Sender<WireMessage>>>>,
    incoming: Arc<Mutex<mpsc::Receiver<WireMessage>>>,
}

impl NewConnection {
    pub fn new<S>(ws_stream: WebSocketStream<S>) -> Self
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let (outgoing_tx, outgoing_rx) = mpsc::channel(100);
        let (incoming_tx, incoming_rx) = mpsc::channel(100);
        let conn = Self {
            outgoing: outgoing_tx,
            pending: Arc::new(Mutex::new(HashMap::new())),
            incoming: Arc::new(Mutex::new(incoming_rx)),
        };

        let task_conn = conn.clone();
        tokio::spawn(async move {
            if let Err(err) = task_conn.run(ws_stream, outgoing_rx, incoming_tx).await {
                eprintln!("Connection error: {err}");
            }
        });

        conn
    }

    pub async fn run<S>(
        self,
        ws_stream: WebSocketStream<S>,
        mut outgoing: mpsc::Receiver<WireMessage>,
        incoming: mpsc::Sender<WireMessage>,
    ) -> Result<(), tungstenite::Error>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let (mut write, mut read) = ws_stream.split();
        println!("Connection task started");
        loop {
            tokio::select! {
                // Application -> WebSocket
                wire_message = outgoing.recv() => {
                    match wire_message {
                        Some(wire_message) => {
                          write.send(wire_message.try_into().map_err(|e:serde_json::Error| tungstenite::Error::Utf8(e.to_string()))?).await?;
                        }
                        None => break,
                    }
                }

                // WebSocket -> Application
                message = read.next() => {
                    println!("Received WebSocket message: {:?}", message);
                    match message {
                        Some(Ok(message)) => {
                            if message.is_close() {
                                break;
                            }

                            let wire_message: WireMessage = message
                                .try_into()
                                .map_err(|e: serde_json::Error| {
                                    tungstenite::Error::Utf8(e.to_string())
                                })?;

                            match wire_message {
                                WireMessage::Request { .. } => {
                                    if incoming.send(wire_message).await.is_err() {
                                        break;
                                    }
                                }

                                WireMessage::Response { id, message } => {
                                    if let Some(tx) = self.pending.lock().await.remove(&id) {
                                        let _ = tx.send(WireMessage::Response { id, message });
                                    }
                                }
                            }
                        }
                        Some(Err(err)) => return Err(err),
                        None => break,
                    }
                }
            }
        }

        Ok(())
    }

    pub async fn request(&self, app_message: AppRequest) -> Result<WireMessage, Box<dyn Error>> {
        let id = UuidString(Uuid::new_v4().to_string());
        let wire_message = WireMessage::request(id.clone(), app_message);
        let (one_sndr, one_recvr) = oneshot::channel::<WireMessage>();
        self.pending.lock().await.insert(id.clone(), one_sndr);
        if let Err(err) = self.outgoing.send(wire_message).await {
            self.pending.lock().await.remove(&id);
            return Err(err.into());
        }
        let resp = one_recvr.await?;

        Ok(resp)
    }

    pub async fn next_request(&self) -> Option<WireMessage> {
        self.incoming.lock().await.recv().await
    }

    pub async fn respond(
        &self,
        request: WireMessage,
        response: AppResponse,
    ) -> Result<(), tungstenite::Error> {
        let id = request.get_id();

        self.outgoing
            .send(WireMessage::response(id, response))
            .await
            .map_err(|e| tungstenite::Error::AttackAttempt)?; // TODO: FIX this jugaad

        Ok(())
    }
}
