 

use crate::{jupiter::types::RoutePlan, types::Token};

#[derive(Debug,Clone)]
pub struct ArbitrageOpportunity {
    pub input_amount: u64,
    pub profit_amount: i64,
    pub swap_route: Vec<RoutePlan>
}


#[derive(Debug, Clone)]
pub struct DetectionConfig{
    /// 最小利润阈值（百分比）
    pub min_profit_threshold: f64, 
    /// 要检测的代币对列表地址
    pub target_tokens_mint: Vec<Token>, 
    /// 起始代币的mint地址
    pub start_mint: String, 
    // 起始代币的输入金额
    pub input_amount: u64, 

}