mod google_flow;
mod six;

use alloy::{
    network::EthereumWallet,
    primitives::{Address, FixedBytes, U256},
    providers::{Provider, ProviderBuilder},
    signers::local::PrivateKeySigner,
    sol,
};
use anyhow::Result;
use google_flow::{FlareTelemetryPayload, GoogleFlowClient};
use six::{Axis, SixMatrix};
use std::{env, str::FromStr, time::Duration};
use tokio::time::sleep;
use tracing::{info, warn};

sol! {
    #[sol(rpc)]
    interface IZeroPointAnchor {
        function commitFlare(uint8 axisId, bytes32 stateRoot, uint256 entropyScoreBps) external returns (uint256 epoch);
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let rpc_url = env::var("MONAD_RPC_URL")
        .unwrap_or_else(|_| "https://rpc-mainnet.monadinfra.com".to_string());
    let anchor_addr = Address::from_str(
        &env::var("ZERO_POINT_ANCHOR_ADDRESS")
            .unwrap_or_else(|_| "0x0000000000000000000000000000000000000000".to_string()),
    )?;
    let pk = env::var("PRIVATE_KEY")?;
    let flow_url = env::var("GOOGLE_FLOW_WEBHOOK_URL").unwrap_or_default();
    let threshold: f64 = env::var("FLARE_ENTROPY_THRESHOLD")
        .unwrap_or_else(|_| "0.85".to_string())
        .parse()?;
    let poll_ms: u64 = env::var("POLL_INTERVAL_MS")
        .unwrap_or_else(|_| "300".to_string())
        .parse()?;

    let signer: PrivateKeySigner = pk.parse()?;
    let wallet = EthereumWallet::from(signer);
    let provider = ProviderBuilder::new()
        .with_recommended_fillers()
        .wallet(wallet)
        .on_http(rpc_url.parse()?);

    let anchor = IZeroPointAnchor::new(anchor_addr, provider.clone());
    let flow_client = GoogleFlowClient::new(flow_url);
    let mut matrix = SixMatrix::new(threshold);

    info!("Zero-Point Flare Engine online | Poll: {}ms | Threshold: {}", poll_ms, threshold);

    loop {
        if let Ok(Some(block)) = provider.get_block_by_number(Default::default(), false).await {
            let block_num = block.header.number;
            let block_hash = format!("{:?}", block.header.hash);
            let tx_count = block.transactions.len() as f64;

            // Normalize Monad 3,750 tx/block capacity into SIx Execution & Entropy load
            let exec_load = (tx_count / 3750.0).min(1.0);
            let gas_load = (block.header.gas_used as f64 / block.header.gas_limit.max(1) as f64).min(1.0);

            matrix.update(Axis::Execution, exec_load);
            matrix.update(Axis::Entropy, gas_load);

            for (axis, score) in matrix.critical_axes() {
                warn!("Flare threshold breached on {:?}: {:.4}", axis, score);

                let root_bytes = matrix.compute_state_root(block_num, &block_hash);
                let root_hex = format!("0x{}", hex::encode(root_bytes));
                let bps = U256::from((score * 10_000.0) as u64);

                let tx_hash = if anchor_addr != Address::ZERO {
                    match anchor
                        .commitFlare(axis as u8, FixedBytes::from(root_bytes), bps)
                        .send()
                        .await
                    {
                        Ok(pending) => Some(format!("{:?}", pending.tx_hash())),
                        Err(e) => {
                            warn!("On-chain flare commit skipped/failed: {}", e);
                            None
                        }
                    }
                } else {
                    None
                };

                let _ = flow_client
                    .dispatch(FlareTelemetryPayload {
                        block_number: block_num,
                        axis: axis.as_str().to_string(),
                        axis_id: axis as u8,
                        entropy_score: score,
                        state_root: root_hex,
                        tx_hash,
                    })
                    .await;

                // Reset breached axis post-flare
                matrix.update(axis, 0.0);
            }
        }

        sleep(Duration::from_millis(poll_ms)).await;
    }
}
