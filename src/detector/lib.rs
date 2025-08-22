// Opportunity Detector模块
use futures::future;
use crate::jupiter::{JupiterClient, QuoteRequest, QuoteResponse};
use crate::detector::types::{ArbitrageOpportunity, DetectionConfig};


pub struct OpportunityDetector {
    jupiter_client: JupiterClient,
    config: DetectionConfig,
}

impl OpportunityDetector {
    pub fn new(config: DetectionConfig) -> Self {
        Self {
            jupiter_client: JupiterClient::new(),
            config,
        }
    }
    pub async fn detect_aba_route(&self) -> Vec<ArbitrageOpportunity> {
        let mut opportunities = Vec::new();
        let start_mint = &self.config.start_mint;

        let futures = self.config.target_tokens_mint.iter().map(
            |target| async {
            let quote_request = self.create_quote_request(&start_mint, &target.address, self.config.input_amount);
            let first_res: QuoteResponse = match self.jupiter_client.get_quote(quote_request).await {
                Ok(res) => res,
                Err(e) => {
                    eprintln!("Error getting quote: {}", e);
                    return None;
                }
            };

            let second_req = self.create_quote_request(
                &target.address,
                &start_mint,
                first_res.out_amount.parse::<u64>().unwrap_or(0),
            );
            let second_res: QuoteResponse = match self.jupiter_client.get_quote(second_req).await {
                Ok(res) => res,
                Err(e) => {
                    eprintln!("Error getting second quote: {}", e);
                    return None;
                }
            };
            println!(
                "First quote: {} -> {}  amount: {}, Second quote: {} -> {} amount: {}",
                first_res.input_mint, first_res.output_mint, first_res.out_amount,
                second_res.input_mint, second_res.output_mint, second_res.out_amount
            );
            let profit_amount = second_res.out_amount.parse::<i64>().unwrap_or(0) - self.config.input_amount as i64;
            

            let mut combined_route_plan = first_res.route_plan;
            combined_route_plan.extend(second_res.route_plan);
            Some(ArbitrageOpportunity {
                input_amount: self.config.input_amount,
                profit_amount,
                swap_route: combined_route_plan
            })
        });

        for result in future::join_all(futures).await {
            if let Some(opportunity) = result {
                opportunities.push(opportunity);
            }
        }

        opportunities
    }

    fn create_quote_request(&self, input_mint: &str, output_mint: &str, amount: u64) -> QuoteRequest {
        QuoteRequest {
            input_mint: input_mint.to_string(),
            output_mint: output_mint.to_string(),
            amount,
            slippage_bps: Some(50), // 可以改为从配置中读取
            fee_bps: None,
            swap_mode: Some("ExactIn".to_string()), // 可以改为从配置中读取
        }
    }
}