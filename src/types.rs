use serde::{Serialize,Deserialize};

#[derive(Debug, Serialize, Deserialize,Clone)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    #[serde(rename = "id")]
    pub address: String,
    #[serde(rename = "tokenProgram")]
    pub program_id: String,
    pub symbol: String,
    pub decimals: u8,
}
