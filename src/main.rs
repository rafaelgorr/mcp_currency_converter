pub mod client;
pub mod helpers;
pub mod server;

use std::{env, sync::Arc};

use anyhow::Error;
use client::fastforex::FastForexClient;
use dotenvy::dotenv;
use rmcp::{ServiceExt, transport::stdio};
use server::CurrencyConverter;

#[tokio::main]
async fn main() -> Result<(), Error> {
    dotenv().ok();

    let api_url = env::var("FASTFOREX_API_URL").expect("Retrieve FASTFOREX_API_URL from .env");
    let api_key = env::var("FASTFOREX_API_KEY").expect("Retrieve FASTFOREX_API_KEY from .env");

    let currency_converter_cli = FastForexClient::new(api_url, api_key);
    let service = CurrencyConverter::new(Arc::new(currency_converter_cli))
        .serve(stdio())
        .await?;
    service.waiting().await?;

    Ok(())
}
