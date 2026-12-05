use serde::{Deserialize, Serialize};
use sw_core::category::{GetAllCategoriesRequest, GetAllCategoriesResponse};
use tokio_tungstenite::tungstenite::{self, Message};

#[derive(Debug, Serialize, Deserialize)]
pub struct UuidString(pub String);

#[derive(Debug, Serialize, Deserialize)]
pub enum WireMessage {
    Request { id: UuidString, message: AppMessage },
    Response { id: UuidString, message: AppMessage },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum AppMessage {
    GetAllCategories(GetAllCategoriesRequest),
    GetAllCategoriesResponse(GetAllCategoriesResponse),
}

impl TryFrom<AppMessage> for Message {
    type Error = serde_json::Error;

    fn try_from(value: AppMessage) -> Result<Self, Self::Error> {
        let json = serde_json::to_string(&value)?;
        Ok(Message::Text(json.into()))
    }
}

impl TryFrom<Message> for AppMessage {
    type Error = serde_json::Error;

    fn try_from(value: Message) -> Result<Self, Self::Error> {
        match value {
            Message::Text(val) => {
                let app_msg: AppMessage = serde_json::from_str(&val)?;
                return Ok(app_msg);
            }
            _ => return Err(serde::de::Error::custom("Expected text message")),
        }
    }
}

impl TryFrom<WireMessage> for Message {
    type Error = serde_json::Error;

    fn try_from(value: WireMessage) -> Result<Self, Self::Error> {
        let json = serde_json::to_string(&value)?;
        Ok(Message::Text(json.into()))
    }
}

impl TryFrom<Message> for WireMessage {
    type Error = serde_json::Error;

    fn try_from(value: Message) -> Result<Self, Self::Error> {
        match value {
            Message::Text(val) => {
                let app_msg: WireMessage = serde_json::from_str(&val)?;
                return Ok(app_msg);
            }
            _ => return Err(serde::de::Error::custom("Expected text message")),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("connection error: {0}")]
    Transport(#[from] tungstenite::Error),
    #[error("peer sent an invalid message: {0}")]
    BadMessage(#[from] serde_json::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("timeout error")]
    Timeout,
}
// #[derive(Serialize, Deserialize, Debug)]
// pub enum Msg {
//     Hello { device_name: String },
//     Echo(String),
//     Bye,
//     Tick(i32),
//     Tock(i32),
// }
//
// pub fn encode(msg: &Msg) -> Message {
//     Message::text(serde_json::to_string(msg).unwrap())
// }
//
// pub fn decode(text: &str) -> Result<Msg, SyncError> {
//     let val: Msg = serde_json::from_str(text).map_err(|e| SyncError::BadMessage(e))?;
//     Ok(val)
// }
//
// pub async fn recv<S>(read: &mut S) -> Result<Option<Msg>, SyncError>
// where
//     S: Stream<Item = Result<Message, tungstenite::Error>> + Unpin,
// {
//     while let Some(m) = read.next().await {
//         match m? {
//             Message::Text(t) => return Ok(Some(decode(&t)?)),
//             Message::Close(_) => return Ok(None),
//             _ => {} // ping/pong/binary: skip
//         }
//     }
//     Ok(None)
// }
