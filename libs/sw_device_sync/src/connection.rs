use futures_util::{SinkExt, StreamExt};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::mpsc,
};
use tokio_tungstenite::{WebSocketStream, tungstenite::Error};

use crate::AppMessage;

pub struct Connection<S> {
    ws_stream: WebSocketStream<S>,
}

impl<S> Connection<S> {
    pub fn new(ws_stream: WebSocketStream<S>) -> Self {
        Self { ws_stream }
    }
}

impl<S> Connection<S>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    pub async fn run(
        self,
        mut outgoing: mpsc::Receiver<AppMessage>,
        incoming: mpsc::Sender<AppMessage>,
    ) -> Result<(), Error> {
        let (mut write, mut read) = self.ws_stream.split();

        loop {
            tokio::select! {
                // Application -> WebSocket
                app_message = outgoing.recv() => {
                    match app_message {
                        Some(app_message) => {
                          write.send(app_message.try_into().map_err(|e:serde_json::Error|Error::Utf8(e.to_string()))?).await?;
                        }
                        None => break,
                    }
                }

                // WebSocket -> Application
                message = read.next() => {
                    match message {
                        Some(Ok(message)) => {
                            if message.is_close() {
                                break;
                            }

                            if incoming.send(message.try_into().map_err(|e: serde_json::Error| Error::Utf8(e.to_string()))?).await.is_err() {
                                break;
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
}
