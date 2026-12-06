use std::error::Error;

use sw_core::{api::category::GetAllCategoriesRequest, store::categories::get_all_categories};
use sw_device_sync::protocol::{AppRequest, AppResponse, WireMessage};
use tokio_tungstenite::tungstenite;

// run on phone
// client.rs
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let ch = sw_device_sync::client::connect("ws://127.0.0.1:9001").await?;
    let handler_connection = ch.clone();

    tokio::spawn(async move {
        while let Some(request) = handler_connection.next_request().await {
            let response = process_request(&request).await?;

            handler_connection.respond(request, response).await?;
        }

        Ok::<(), tokio_tungstenite::tungstenite::Error>(())
    });

    let x = ch
        .request(AppRequest::GetAllCategories(GetAllCategoriesRequest {
            parent_id: None,
        }))
        .await?;

    println!("RESP: {x:?}");
    Ok(())
}

async fn process_request(wire_message: &WireMessage) -> Result<AppResponse, tungstenite::Error> {
    match wire_message {
        WireMessage::Request { id, message } => match message {
            AppRequest::GetAllCategories(get_all_categories_request) => {
                Ok(AppResponse::GetAllCategories(
                    get_all_categories(get_all_categories_request.clone()).await,
                ))
            }
        },
        WireMessage::Response { id, message } => unimplemented!("THIS SHOULDNT REACH IDEALLY!!!"),
    }
}
