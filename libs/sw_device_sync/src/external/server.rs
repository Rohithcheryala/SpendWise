use std::error::Error;

use sw_core::category::get_all_categories;
use sw_device_sync::protocol::{AppMessage, WireMessage};

// run on laptop
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut sh = sw_device_sync::new_server::listen("127.0.0.1:9001").await?;

    loop {
        let x = sh.receive().await;
        match x {
            Ok(val) => {
                let resp = server_process(val).await;
                sh.send(resp).await?
            }
            Err(e) => {
                println!("got Err: {e} --- Exiting");
                break;
            }
        }
    }
    Ok(())
}

async fn server_process(wire_message: WireMessage) -> WireMessage {
    match wire_message {
        WireMessage::Request { id, message } => match message {
            AppMessage::GetAllCategories(get_all_categories_request) => WireMessage::Response {
                id,
                message: AppMessage::GetAllCategoriesResponse(
                    get_all_categories(get_all_categories_request).await,
                ),
            },
            AppMessage::GetAllCategoriesResponse(get_all_categories_response) => todo!(),
        },
        WireMessage::Response { id, message } => todo!(),
    }
}
