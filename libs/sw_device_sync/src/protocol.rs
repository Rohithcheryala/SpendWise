use serde::{Deserialize, Serialize};
use sw_core::api::category::{GetAllCategoriesRequest, GetAllCategoriesResponse};
use tokio_tungstenite::tungstenite::{self, Message};

#[derive(Debug, Serialize, Deserialize, PartialEq, PartialOrd, Eq, Ord, Hash, Clone)]
pub struct UuidString(pub String);

#[derive(Debug, Serialize, Deserialize)]
pub enum WireMessage {
    Request {
        id: UuidString,
        message: AppRequest,
    },
    Response {
        id: UuidString,
        message: AppResponse,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppRequest {
    GetAllCategories(GetAllCategoriesRequest),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppResponse {
    GetAllCategories(GetAllCategoriesResponse),
}

impl WireMessage {
    pub fn request(id: UuidString, message: AppRequest) -> Self {
        Self::Request { id, message }
    }

    pub fn response(id: UuidString, message: AppResponse) -> Self {
        Self::Response { id, message }
    }

    pub fn get_id(&self) -> UuidString {
        match self {
            WireMessage::Request { id, message: _ } => id.clone(),
            WireMessage::Response { id, message: _ } => id.clone(),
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
