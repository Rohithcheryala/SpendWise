// Device sync integration for Tauri desktop
use std::sync::Arc;
use std::sync::Mutex as SyncMutex;
use tokio::sync::Mutex as AsyncMutex;
use tauri::{State, AppHandle, Emitter};
use serde_json::json;
use sw_device_sync::{
    server,
    connection::NewConnection,
    protocol::{AppRequest, AppResponse, WireMessage},
};

/// Shared device-sync state managed by Tauri.
struct DeviceSyncState {
    /// The active WebSocket connection to a paired phone (if any).
    connection: Arc<AsyncMutex<Option<NewConnection>>>,
    /// The WebSocket server URL (e.g. `ws://192.168.1.10:7878`) shown in the QR code.
    server_url: SyncMutex<Option<String>>,
}

#[tauri::command]
async fn start_pairing_server(
    port: u16,
    state: State<'_, DeviceSyncState>,
    app: AppHandle,
) -> Result<String, String> {
    let addr = format!("0.0.0.0:{}", port);

    // Detect the local LAN IP so the QR code points to a reachable address.
    let local_ip = local_ipaddress::get()
        .map(|ip| ip.to_string())
        .unwrap_or("0.0.0.0".to_string());
    let server_url = format!("ws://{}:{}", local_ip, port);

    // Persist the URL so the frontend can read it for the QR code.
    *state.server_url.lock().unwrap() = Some(server_url.clone());

    // Spawn a background task that blocks on server::listen() until a phone connects.
    let conn_state = Arc::clone(&state.connection);
    let app_handle = app.clone();

    tauri::async_runtime::spawn(async move {
        match server::listen(&addr).await {
            Ok(conn) => {
                *conn_state.lock().await = Some(conn);
                let _ = app_handle.emit("device-sync:connected", json!({"status": "connected"}));
            }
            Err(err) => {
                eprintln!("Pairing server listen error: {err}");
                let _ = app_handle.emit(
                    "device-sync:error",
                    json!({"error": err.to_string()}),
                );
            }
        }
    });

    Ok(server_url)
}

#[tauri::command]
async fn stop_pairing_server(state: State<'_, DeviceSyncState>) -> Result<(), String> {
    *state.connection.lock().await = None;
    *state.server_url.lock().unwrap() = None;
    Ok(())
}

#[tauri::command]
fn get_server_url(state: State<'_, DeviceSyncState>) -> Option<String> {
    state.server_url.lock().unwrap().clone()
}

#[tauri::command]
async fn send_sync_request(
    request_type: String,
    payload: String,
    state: State<'_, DeviceSyncState>,
) -> Result<String, String> {
    let conn = {
        let guard = state.connection.lock().await;
        guard.as_ref().cloned().ok_or("not connected to a phone")?
    };

    // Build the AppRequest from the type + JSON payload.
    let app_request = match request_type.as_str() {
        "GetAllCategories" => {
            let req: sw_core::api::category::GetAllCategoriesRequest =
                serde_json::from_str(&payload).map_err(|e| format!("invalid payload: {e}"))?;
            AppRequest::GetAllCategories(req)
        }
        _ => return Err(format!("unknown request type: {request_type}")),
    };

    let response = conn.request(app_request).await.map_err(|e| format!("request failed: {e}"))?;

    // Serialize the response back to JSON for the frontend.
    let response_json = match response {
        WireMessage::Response { message, .. } => match message {
            AppResponse::GetAllCategories(resp) => {
                serde_json::to_string(&resp).map_err(|e| format!("serialize failed: {e}"))?
            }
        },
        WireMessage::Request { .. } => return Err("unexpected request message".to_string()),
    };

    Ok(response_json)
}

#[tauri::command]
async fn connection_status(state: State<'_, DeviceSyncState>) -> Result<String, String> {
    let conn = state.connection.lock().await;
    if conn.is_some() {
        Ok("connected".to_string())
    } else {
        Ok("idle".to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(DeviceSyncState {
            connection: Arc::new(AsyncMutex::new(None)),
            server_url: SyncMutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            start_pairing_server,
            stop_pairing_server,
            get_server_url,
            send_sync_request,
            connection_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}
