use futures_util::{SinkExt, StreamExt};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::mpsc,
};
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{Error, Message},
};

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
        mut outgoing: mpsc::Receiver<Message>,
        incoming: mpsc::Sender<Message>,
    ) -> Result<(), Error> {
        let (mut write, mut read) = self.ws_stream.split();

        loop {
            tokio::select! {
                // Application -> WebSocket
                message = outgoing.recv() => {
                    match message {
                        Some(message) => {
                            write.send(message).await?;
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

                            if incoming.send(message).await.is_err() {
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
