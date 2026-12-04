use core::fmt;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FastForexCurrenciesResponse {
    pub currencies: HashMap<String, String>,
}

impl fmt::Display for FastForexCurrenciesResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let result = self.currencies.iter().fold(
            String::from("Currencies:\n"),
            |acc, (currency, description)| {
                format!(
                    "{acc}\tCurrency code from {} is \"{}\"\n",
                    description, currency
                )
            },
        );
        write!(f, "{result}")
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FastForexFetchOneResponse {
    pub base: String,
    pub result: HashMap<String, f32>,
    pub updated: String,
    pub ms: i32,
}

impl fmt::Display for FastForexFetchOneResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let from = &self.base;
        let result = match self.result.iter().next() {
            Some((to, value)) => {
                format!("Conversion {from} --> {to} is {value}.")
            }
            None => format!("Conversion not found"),
        };

        write!(f, "{result}")
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FastForexFetchMultiResponse {
    pub base: String,
    pub results: HashMap<String, f32>,
    pub updated: String,
    pub ms: i32,
}

impl fmt::Display for FastForexFetchMultiResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let from = &self.base;
        let result = self
            .results
            .iter()
            .fold(String::from("Conversions:\n"), |acc, (to, value)| {
                format!("{acc}\t{from} --> {to}  {value}\n")
            });

        write!(f, "{result}")
    }
}
