#[flutter_rust_bridge::frb(sync)]
pub fn greet3(name: String) -> String {
    format!("Hello, {name}!")
}

pub fn rust_add(a: i32, b: i32) -> i32 {
    a + b
}

// ── Device sync FFI (phone side) ──────────────────────────────────────
// These wrap `sw_device_sync` so Flutter can connect to the desktop
// WebSocket server and exchange sync messages.

use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;
use sw_device_sync::{
    client,
    connection::NewConnection,
    protocol::{AppRequest, AppResponse, WireMessage},
};

static CONNECTIONS: Lazy<Mutex<HashMap<i32, NewConnection>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
static NEXT_ID: Lazy<Mutex<i32>> = Lazy::new(|| Mutex::new(1));

pub async fn connect_to_device(address: String) -> Result<i32, String> {
    let conn = client::connect(&address)
        .await
        .map_err(|e| format!("connect failed: {e}"))?;
    let id = {
        let mut next = NEXT_ID.lock().unwrap();
        let id = *next;
        *next += 1;
        id
    };
    CONNECTIONS.lock().unwrap().insert(id, conn);
    Ok(id)
}

pub async fn send_request(
    conn_id: i32,
    request_json: String,
) -> Result<String, String> {
    let conn = {
        let map = CONNECTIONS.lock().unwrap();
        map.get(&conn_id)
            .cloned()
            .ok_or_else(|| format!("connection {conn_id} not found"))?
    };

    let app_request: AppRequest =
        serde_json::from_str(&request_json).map_err(|e| format!("invalid request: {e}"))?;

    let wire_response = conn
        .request(app_request)
        .await
        .map_err(|e| format!("request failed: {e}"))?;

    let response_json =
        serde_json::to_string(&wire_response).map_err(|e| format!("serialize failed: {e}"))?;
    Ok(response_json)
}

pub async fn next_request(conn_id: i32) -> Result<String, String> {
    let conn = {
        let map = CONNECTIONS.lock().unwrap();
        map.get(&conn_id)
            .cloned()
            .ok_or_else(|| format!("connection {conn_id} not found"))?
    };

    let wire_message = conn.next_request().await.ok_or("connection closed")?;

    let json =
        serde_json::to_string(&wire_message).map_err(|e| format!("serialize failed: {e}"))?;
    Ok(json)
}

pub async fn respond_to_request(
    conn_id: i32,
    request_json: String,
    response_json: String,
) -> Result<(), String> {
    let conn = {
        let map = CONNECTIONS.lock().unwrap();
        map.get(&conn_id)
            .cloned()
            .ok_or_else(|| format!("connection {conn_id} not found"))?
    };

    let request: WireMessage =
        serde_json::from_str(&request_json).map_err(|e| format!("invalid request: {e}"))?;
    let response: AppResponse =
        serde_json::from_str(&response_json).map_err(|e| format!("invalid response: {e}"))?;

    conn.respond(request, response)
        .await
        .map_err(|e| format!("respond failed: {e}"))?;
    Ok(())
}

pub async fn close_connection(conn_id: i32) -> Result<(), String> {
    CONNECTIONS.lock().unwrap().remove(&conn_id);
    Ok(())
}
