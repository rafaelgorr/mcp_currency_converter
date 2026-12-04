use rmcp::schemars::{self, JsonSchema};

#[derive(serde::Deserialize, JsonSchema)]
pub struct MCPFetchOneRequest {
    pub from: String,
    pub to: String,
}

#[derive(serde::Deserialize, JsonSchema)]
pub struct MCPFetchMultiRequest {
    pub from: String,
    pub to: Vec<String>,
}
