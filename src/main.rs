pub mod client;
pub mod helpers;
pub mod server;

use anyhow::Error;
use rmcp::{ServiceExt, transport::stdio};
use server::CurrencyConverter;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let service = CurrencyConverter::new().serve(stdio()).await?;
    service.waiting().await?;

    Ok(())
}
