use std::collections::HashMap;

use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
pub struct MCPCurrenciesResponse {
    pub currencies: HashMap<String, String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct MCPFetchOneResponse {
    pub from: String,
    pub to: String,
    pub value: f64,
}

#[derive(Deserialize, JsonSchema)]
pub struct MCPFetchMultiResponse {
    pub from: String,
    pub to: Vec<String>,
}
