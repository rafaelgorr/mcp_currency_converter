mod response;

use reqwest::Error;
use response::{
    FastForexCurrenciesResponse, FastForexFetchMultiResponse, FastForexFetchOneResponse,
};

pub struct FastForexClient {
    client: reqwest::Client,
    api_url: String,
    api_key: String,
}

impl FastForexClient {
    pub fn new(api_url: String, api_key: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            api_key,
            api_url,
        }
    }

    pub async fn get_currencies(&self) -> Result<FastForexCurrenciesResponse, Error> {
        let url = format!("{}/currencies", &self.api_url);
        let response = self
            .client
            .get(url)
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;

        let response_json = response.json::<FastForexCurrenciesResponse>().await?;
        Ok(response_json)
    }

    pub async fn fetch_one(
        &self,
        from: String,
        to: String,
    ) -> Result<FastForexFetchOneResponse, Error> {
        let url = format!("{}/fetch-one?from={from}&to={to}", &self.api_url);
        let response = self
            .client
            .get(url)
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;

        let response_json = response.json::<FastForexFetchOneResponse>().await?;
        Ok(response_json)
    }

    pub async fn fetch_multi(
        &self,
        from: String,
        to: Vec<String>,
    ) -> Result<FastForexFetchMultiResponse, Error> {
        let to_str = to
            .iter()
            .map(|to| to.to_string())
            .collect::<Vec<String>>()
            .join(",");
        // .fold(String::new(), |acc, to| format!("{},{}", acc, to));
        let url = format!("{}/fetch-multi?from={from}&to={}", &self.api_url, to_str);
        let response = self
            .client
            .get(url)
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;

        let response_json = response.json::<FastForexFetchMultiResponse>().await?;
        Ok(response_json)
    }
}
