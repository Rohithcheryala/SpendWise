use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::io;
use tokio_tungstenite::tungstenite;

// Setup: caller decides retry / show message
#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("bind {addr}: {source}")]
    Bind { addr: String, source: io::Error },
    #[error("accept: {0}")]
    Accept(io::Error),
    #[error("handshake: {0}")]
    Handshake(tungstenite::Error),
}

// Why the connection ended: stored once, shared
#[derive(Debug, thiserror::Error)]
pub enum CloseReason {
    #[error("peer closed")]
    PeerClosed,
    #[error("transport: {0}")]
    Transport(tungstenite::Error),
    #[error("bad message: {0}")]
    Protocol(serde_json::Error),
    #[error("all handles dropped")]
    LocalDropped,
}

// What request() callers can match on
#[derive(Debug, thiserror::Error)]
pub enum RequestError {
    #[error("connection closed: {0}")]
    Closed(Arc<CloseReason>),
    #[error("remote failed: {0}")]
    Remote(RemoteError),
}

#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
#[error("{code:?}: {message}")]
pub struct RemoteError {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
pub enum ErrorCode {
    Internal,
    NotFound,
    Unsupported,
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}
