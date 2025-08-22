use crate::jupiter::{JupiterClient, SwapRequest};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::transaction::VersionedTransaction;

pub struct TransactionBuilder {
    jupiter_client: JupiterClient,
    user_public_key: Pubkey,
}

impl TransactionBuilder {
    pub fn new(user_public_key: Pubkey) -> Self {
        Self {
            jupiter_client: JupiterClient::new(),
            user_public_key,
        }
    }

    pub async fn build_transaction(
        &self,
        execution_plan: &ExecutionPlan,
    ) -> Result<VersionedTransaction, anyhow::Error> {
        let swap_req = SwapRequest {
            quote_response: &execution_plan.selected_path.swap_route.quote,
            user_public_key: self.user_public_key.to_string(),
            wrap_and_unwrap_sol: true, // Automatically wrap/unwrap SOL
        };

        let swap_resp = self.jupiter_client.swap(&swap_req).await?;

        // Decode the base64 transaction
        let tx_bytes = base64::decode(swap_resp.swap_transaction)?;
        let tx: VersionedTransaction = bincode::deserialize(&tx_bytes)?;

        Ok(tx)
    }
}