 use dotenv::dotenv;
use solana_arbitrage_bot::executor::Executor;
use solana_arbitrage_bot::{detector::lib::OpportunityDetector, types::Token};
use solana_arbitrage_bot::detector::DetectionConfig;
use solana_sdk::signature::Keypair;
use solana_sdk::signer::Signer;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;
use std::collections::HashMap;
use tracing::{info, Level};
use tracing_subscriber::fmt::time::SystemTime;

fn read_keypair()->Keypair{
    let keypair_path = env::var("KEYPAIR_PATH").expect("keypair path not set");
    let data = std::fs::read_to_string(&keypair_path).expect("unable to read file");

    let secret_bytes: Vec<u8> = serde_json::from_str(&data).expect("invalid json");

    let keypair = Keypair::from_bytes(&secret_bytes).expect("invalid keypair bytes");
    keypair
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Load environment variables from .env file
    dotenv().ok();
        // 配置文件输出（异步）
    let file_appender = tracing_appender::rolling::daily("log", "app.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    // 只显示 info 及以上级别的信息
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_target(false)
        .with_timer(SystemTime)
        .with_writer(non_blocking) // 输出到文件
        .init();

    let rpc_url = env::var("RPC_URL").expect("RPC_URL must be set");
    let start_mint = env::var("START_MINT").expect("START_ENV must be set");
    let keypair = read_keypair();
    // Open the tokens file.
    let file = File::open("tokens.json")?;
    let reader = BufReader::new(file);

    let mut token_list:Vec<Token> = serde_json::from_reader(reader)?;
    token_list = token_list[0..10].to_vec();
    // let token_map = token_list.iter().map(|token| (token.address.clone(), token.clone())).collect::<HashMap<_, _>>();

    let detect_config = DetectionConfig{
        min_profit_threshold: 0.0,
        target_tokens_mint: token_list.clone(),
        start_mint: start_mint,
        input_amount: 10000000,
    };
    let detector = OpportunityDetector::new(detect_config);
    let opportunities = detector.detect_aba_route().await;
    
    let executor = Executor::new(
        keypair,
        &rpc_url
    );
    for oppo in opportunities{
        let _ = executor.simulate_swap(oppo.swap_route).await;
    }
    Ok(())
}   
