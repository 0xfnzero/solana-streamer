//! GRPC_ENDPOINT=... GRPC_AUTH_TOKEN=... cargo run --example meteora_alpha_vault_deposits
use solana_streamer_sdk::streaming::{
    event_parser::{
        common::{filter::EventTypeFilter, EventType},
        DexEvent, Protocol,
    },
    grpc::ClientConfig,
    yellowstone_grpc::TransactionFilter,
    YellowstoneGrpc,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let grpc = YellowstoneGrpc::new_with_config(
        std::env::var("GRPC_ENDPOINT")?,
        std::env::var("GRPC_AUTH_TOKEN").ok(),
        ClientConfig::default(),
    )?;
    let protocol = Protocol::MeteoraAlphaVault;
    let filter = TransactionFilter {
        account_include: protocol.get_program_id().iter().map(ToString::to_string).collect(),
        account_exclude: vec![],
        account_required: vec![],
    };
    grpc.subscribe_events_immediate(
        vec![protocol],
        None,
        vec![filter],
        vec![],
        Some(EventTypeFilter::include_only(vec![EventType::MeteoraAlphaVaultEscrowDeposit])),
        None,
        |event| {
            if let DexEvent::MeteoraAlphaVaultEscrowDepositEvent(e) = event {
                // Raw deposit-token units; resolve mint/decimals outside the hot path.
                println!(
                    "signature={} vault={} escrow={} owner={} amount={} vault_total_deposit={}",
                    e.metadata.signature,
                    e.vault,
                    e.escrow,
                    e.owner,
                    e.amount,
                    e.vault_total_deposit
                );
            }
        },
    )
    .await?;
    tokio::signal::ctrl_c().await?;
    grpc.stop().await;
    Ok(())
}
