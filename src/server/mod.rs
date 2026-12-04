pub mod request;
pub mod response;

use std::sync::Arc;

use request::{MCPFetchMultiRequest, MCPFetchOneRequest};
use response::{MCPCurrenciesResponse, MCPFetchMultiResponse, MCPFetchOneResponse};
use rmcp::{
    ErrorData, ServerHandler,
    handler::server::{
        tool::{ToolRouter, schema_for_output},
        wrapper::Parameters,
    },
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};

use crate::{
    client::fastforex::{
        FastForexClient,
        response::{
            FastForexCurrenciesResponse, FastForexFetchMultiResponse, FastForexFetchOneResponse,
        },
    },
    helpers::response::dual_channel_result,
};

#[derive(Clone)]
pub struct CurrencyConverter {
    tool_router: ToolRouter<CurrencyConverter>,
    client: Arc<FastForexClient>,
}

#[tool_router(router = tool_router)]
impl CurrencyConverter {
    pub fn new(client: Arc<FastForexClient>) -> Self {
        Self {
            tool_router: Self::tool_router(),
            client,
        }
    }

    #[tool(
        description = "Get list of supported currencies",
        output_schema = schema_for_output::<MCPCurrenciesResponse>()
    )]
    async fn get_currencies(&self) -> Result<CallToolResult, ErrorData> {
        let data: FastForexCurrenciesResponse = match self.client.get_currencies().await {
            Ok(data) => data,
            Err(error) => {
                return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                    "{}",
                    error.to_string()
                ))]));
            }
        };

        let result = data.to_string();

        dual_channel_result(result, data)
    }

    #[tool(
        description = "Get a currency conversion",
        output_schema = schema_for_output::<MCPFetchOneResponse>()
    )]
    async fn get_conversion(
        &self,
        Parameters(MCPFetchOneRequest { from, to }): Parameters<MCPFetchOneRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        let data: FastForexFetchOneResponse =
            match self.client.fetch_one(from.clone(), to.clone()).await {
                Ok(data) => data,
                Err(error) => {
                    return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                        "{}",
                        error.to_string()
                    ))]));
                }
            };

        let result = data.to_string();

        dual_channel_result(result, data)
    }

    #[tool(
        description = "Get multiple currency conversions",
        output_schema = schema_for_output::<MCPFetchMultiResponse>()
    )]
    async fn get_conversions(
        &self,
        Parameters(MCPFetchMultiRequest { from, to }): Parameters<MCPFetchMultiRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        let data: FastForexFetchMultiResponse = match self.client.fetch_multi(from, to).await {
            Ok(data) => data,
            Err(error) => {
                return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                    "{}",
                    error.to_string()
                ))]));
            }
        };

        let result = data.to_string();

        dual_channel_result(result, data)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for CurrencyConverter {
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::default();
        info.server_info = Implementation::new("mcp_currency_converter", "1.0.0");
        info.capabilities = ServerCapabilities::builder().enable_tools().build();
        info
    }
}
