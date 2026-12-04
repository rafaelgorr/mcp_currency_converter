use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct FastForexCurrenciesResponse {
    pub currencies: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FastForexFetchOneResponse {
    pub base: String,
    pub result: HashMap<String, f32>,
    pub updated: String,
    pub ms: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FastForexFetchMultiResponse {
    pub base: String,
    pub results: HashMap<String, f32>,
    pub updated: String,
    pub ms: i32,
}
