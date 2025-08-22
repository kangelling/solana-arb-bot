use std::str::FromStr;

use solana_sdk::{
    transaction::Transaction,
    message::Message,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
};
use solana_client::{nonblocking::rpc_client, rpc_client::RpcClient};
use crate::{detector::types::ArbitrageOpportunity, jupiter::types::RoutePlan};

pub struct Executor {
    payer: Keypair,
    client: solana_client::rpc_client::RpcClient,
}

impl Executor {
    pub fn new(payer:Keypair,rpc_url: &str) -> Self {
        Executor { 
            payer:payer,
            client: RpcClient::new(rpc_url)
        }
    }

    pub async fn simulate_swap(&self,routes:Vec<RoutePlan>) -> Result<(), Box<dyn std::error::Error>> {
        // 构建交易
        let rpc_client = &self.client;
        let payer = &self.payer;
        let instructions = self.build_instructions(&payer.pubkey(), routes)?;
        let message = Message::new(&instructions, Some(&payer.pubkey()));
        let transaction = Transaction::new(&[&payer], message, rpc_client.get_latest_blockhash()?);

        // 模拟交易
        let simulation_result = rpc_client.simulate_transaction(&transaction)?;
        if simulation_result.value.err.is_some() {
            eprintln!("Simulation failed: {:?}", simulation_result.value.err);
            return Err("Simulation failed".into());
        }

        println!("Simulation successful: {:?}", simulation_result.value.logs);
        Ok(())
    }

    fn build_instructions(&self, payer: &Pubkey,routes:Vec<RoutePlan>) -> Result<Vec<solana_sdk::instruction::Instruction>, Box<dyn std::error::Error>> {
        let mut instructions = Vec::new();

        for route in routes.iter() {
            // 根据 RoutePlan 构建指令
            let instruction = system_instruction::transfer(
                payer,
                &Pubkey::from_str(&route.swap_info.input_mint).unwrap(),
                route.swap_info.out_amount.parse::<u64>()?,
            );
            instructions.push(instruction);
        }

        Ok(instructions)
    }
}

