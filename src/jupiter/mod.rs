
pub mod types;
pub mod example;

use reqwest::Response;
pub use types::{
    QuoteRequest, QuoteResponse, SwapRequest, SwapResponse
};


use anyhow::Result;

pub struct JupiterClient{
    client: reqwest::Client,
}

impl JupiterClient {
    pub fn new() -> Self {
        JupiterClient {
            client: reqwest::Client::new(),
        }
    }

    pub async fn get_quote(
        &self,
        quote_req: QuoteRequest
    ) -> Result<QuoteResponse, anyhow::Error> {
        let url = format!(
"https://lite-api.jup.ag/swap/v1/quote?inputMint={}&outputMint={}&amount={}&slippageBps={}",
quote_req.input_mint, quote_req.output_mint, quote_req.amount, quote_req.slippage_bps.unwrap_or(50));
        let response= self.client.get(url).send().await;
        match response {
            Ok(resp) => {
                if resp.status().is_success() {
                    let quote: QuoteResponse = resp.json().await?;
                    return Ok(quote);
                } else {
                    return Err(anyhow::anyhow!("Failed to get quote: {}", resp.status()));
                }
            }
            Err(e) => {
                return Err(anyhow::anyhow!("Request error: {}", e));
            }
        }
    }

    pub async fn get_instruction(&self,quote_res:QuoteResponse)->Result<(),anyhow::Error> {

        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("Content-Type", "application/json".parse()?);
        headers.insert("Accept", "application/json".parse()?);

        let json: serde_json::Value = serde_json::to_value(quote_res)?;

        let request = self.client.request(reqwest::Method::POST, "https://lite-api.jup.ag/swap/v1/swap-instructions")
            .headers(headers)
            .json(&json);

        let response = request.send().await?;
        println!("{:?}",response.json().await?);
        Ok(())
    }
    pub async fn swap(&self, swap_req: &SwapRequest<'_>) -> Result<SwapResponse> {
        let url = "https://lite-api.jup.ag/swap/v1/swap";
        let response = self.client.post(url).json(swap_req).send().await;

        match response {
            Ok(resp) => {
                if resp.status().is_success() {
                    let swap_resp: SwapResponse = resp.json().await?;
                    Ok(swap_resp)
                } else {
                    Err(anyhow::anyhow!(
                        "Failed to get swap transaction: {} - {}",
                        resp.status(),
                        resp.text().await?
                    ))
                }
            }
            Err(e) => Err(anyhow::anyhow!("Request error: {}", e)),
        }
    }
}