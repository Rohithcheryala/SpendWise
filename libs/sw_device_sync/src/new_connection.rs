// new_connection.rs
use futures_util::{SinkExt, StreamExt};
use sw_core::category::get_all_categories;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{self, Message},
};

use crate::protocol::{AppMessage, UuidString, WireMessage};

pub struct NewConnection<S> {
    ws_stream: WebSocketStream<S>,
}

impl<S> NewConnection<S>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    pub fn new(ws_stream: WebSocketStream<S>) -> Self {
        Self { ws_stream }
    }

    pub async fn send(&mut self, wire_message: WireMessage) -> Result<(), tungstenite::Error>
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        // let msg: Message = app_message
        //     .try_into()
        //     .map_err(|e: serde_json::Error| tungstenite::Error::Utf8(e.to_string()))?;
        let request: Message = wire_message
            .try_into()
            .map_err(|e: serde_json::Error| tungstenite::Error::Utf8(e.to_string()))?;
        self.ws_stream.send(request).await?;

        Ok(())
    }

    pub async fn receive(&mut self) -> Result<WireMessage, tungstenite::Error>
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        match self.ws_stream.next().await {
            Some(Ok(msg)) => {
                let app_message: WireMessage = msg
                    .try_into()
                    .map_err(|e: serde_json::Error| tungstenite::Error::Utf8(e.to_string()))?;
                Ok(app_message)
            }
            Some(Err(err)) => Err(err),
            _ => Err(tungstenite::Error::ConnectionClosed).into(),
        }
    }
}
