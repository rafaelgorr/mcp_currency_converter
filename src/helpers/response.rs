use rmcp::{
    ErrorData,
    model::{CallToolResult, ContentBlock},
};
use serde::Serialize;

/// Build a result carrying both channels.
pub fn dual_channel_result(
    text: String,
    structured: impl Serialize,
) -> Result<CallToolResult, ErrorData> {
    let value = serde_json::to_value(structured).map_err(|e| {
        ErrorData::internal_error(format!("failed to serialize structured content: {e}"), None)
    })?;
    let mut result = CallToolResult::success(vec![ContentBlock::text(text)]);
    result.structured_content = Some(value);
    Ok(result)
}
