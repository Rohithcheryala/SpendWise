use std::error::Error;

use sw_core::store::categories::get_all_categories;
use sw_device_sync::protocol::{AppRequest, AppResponse, WireMessage};
use tokio_tungstenite::tungstenite;

// run on laptop
// server.rs
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let sh = sw_device_sync::server::listen("127.0.0.1:9001").await?;

    let handler_connection = sh.clone();

    tokio::spawn(async move {
        while let Some(request) = handler_connection.next_request().await {
            let response = process_request(&request).await?;

            handler_connection.respond(request, response).await?;
        }

        Ok::<(), tokio_tungstenite::tungstenite::Error>(())
    });
    std::future::pending::<()>().await;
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
