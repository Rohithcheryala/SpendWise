use std::error::Error;

use sw_core::category::GetAllCategoriesRequest;
use sw_device_sync::protocol::{AppMessage, UuidString};
use uuid::Uuid;

// run on phone
// client.rs
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut ch = sw_device_sync::new_client::connect("ws://127.0.0.1:9001").await?;
    let x = ch
        .send(sw_device_sync::protocol::WireMessage::Request {
            id: UuidString(Uuid::new_v4().to_string()),
            message: AppMessage::GetAllCategories(GetAllCategoriesRequest { parent_id: None }),
        })
        .await?;

    let resp = ch.receive().await?;
    println!("RESP: {resp:?}");
    Ok(())
}
