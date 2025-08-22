// 示例文件展示如何使用Jupiter Aggregator API接口模块
use crate::jupiter::{
    JupiterClient, QuoteRequest
};
use anyhow::Result;

pub async fn example_usage() -> Result<()> {
    // 初始化Jupiter客户端
    let jupiter_client = JupiterClient::new();
    
    // 创建报价请求 - 使用实际存在的代币对
    let quote_request = QuoteRequest {
        input_mint: "So11111111111111111111111111111111111111112".to_string(), // SOL
        output_mint: "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v".to_string(), // USDC
        amount: 1000000000, // 0.1 SOL (假设为lamports)
        slippage_bps: Some(50), // 0.5% 滑点
        fee_bps: None,
        swap_mode: Some("ExactIn".to_string()),
    };
    
    // 获取报价
    match jupiter_client.get_quote(
        quote_request
    ).await {
        Ok(quote_response) => {
            println!("Quote received: {} out amount", quote_response.out_amount);
        }
        Err(e) => {
            eprintln!("Failed to get quote: {}", e);
        }
    }

    Ok(())
}