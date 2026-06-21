use solana_client::rpc_client::RpcClient;
use solana_client::rpc_config::CommitmentConfig;
use solana_sdk::signature::{Signer, read_keypair_file};

pub struct WalletInfo {
    pub address: String,
    pub balance_sol: f64,
    pub transactions: Vec<String>,
}

pub fn fetch_wallet_info() -> Result<WalletInfo, Box<dyn std::error::Error>> {
    let keypair_path = dirs::home_dir().unwrap().join(".config/solana/id.json");

    let keypair =
        read_keypair_file(&keypair_path).map_err(|e| format!("Could not read keypair: {}", e))?;

    let pubkey = keypair.pubkey();

    let rpc_url = "https://api.devnet.solana.com";
    let client = RpcClient::new_with_commitment(rpc_url.to_string(), CommitmentConfig::confirmed());

    let balance = client.get_balance(&pubkey)?;
    let balance_sol = balance as f64 / 1_000_000_000.0;

    let signatures = client.get_signatures_for_address(&pubkey)?;
    let transactions: Vec<String> = signatures
        .iter()
        .take(5)
        .map(|s| s.signature.clone())
        .collect();

    Ok(WalletInfo {
        address: pubkey.to_string(),
        balance_sol,
        transactions,
    })
}
