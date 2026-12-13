use solana_streamer_sdk::{
    parser_sdk,
    streaming::{
        event_parser::{
            common::{filter::EventTypeFilter, types::ProtocolType, EventMetadata, EventType},
            core::dispatcher::EventDispatcher,
            DexEvent, Protocol,
        },
        sdk_bridge,
    },
};

#[test]
fn alpha_vault_dispatch_and_filters_preserve_execution_amounts() {
    let program = parser_sdk::instr::program_ids::METEORA_ALPHA_VAULT_PROGRAM_ID;
    let protocol: Protocol = "meteora_alpha_vault".parse().unwrap();
    assert_eq!(protocol.to_string(), "MeteoraAlphaVault");
    assert_eq!(protocol.get_program_id(), vec![program]);
    assert_eq!(EventDispatcher::match_protocol_by_program_id(&program), Some(protocol.clone()));
    let filter = EventTypeFilter::include_only(vec![EventType::MeteoraAlphaVaultEscrowDeposit]);
    let mapped = sdk_bridge::event_type_filter_to_sdk(Some(&filter)).unwrap();
    assert!(mapped.should_include(parser_sdk::grpc::EventType::MeteoraAlphaVaultEscrowDeposit));
    assert!(!mapped.should_include(parser_sdk::grpc::EventType::PumpFunTrade));
    let mut body = vec![0; 112];
    body[..32].fill(1);
    body[32..64].fill(2);
    body[64..96].fill(3);
    body[96..104].copy_from_slice(&100u64.to_le_bytes());
    body[104..112].copy_from_slice(&500u64.to_le_bytes());
    let raw = parser_sdk::logs::meteora_alpha_vault::parse(
        &body,
        parser_sdk::core::events::EventMetadata { slot: 42, tx_index: 3, ..Default::default() },
    )
    .unwrap();
    let adapted =
        sdk_bridge::adapt_event(raw.clone(), None, 123, &[protocol.clone()], Some(&filter))
            .unwrap();
    let DexEvent::MeteoraAlphaVaultEscrowDepositEvent(e) = &adapted else { panic!("deposit") };
    assert_eq!((e.amount, e.vault_total_deposit), (100, 500));
    assert_eq!(e.vault.to_bytes(), [1; 32]);
    assert_eq!(e.escrow.to_bytes(), [2; 32]);
    assert_eq!(e.owner.to_bytes(), [3; 32]);
    assert_eq!(e.metadata.protocol, ProtocolType::MeteoraAlphaVault);
    assert_eq!((e.metadata.slot, e.metadata.tx_index, e.metadata.recv_us), (42, Some(3), 123));
    assert!(sdk_bridge::adapt_event(raw.clone(), None, 123, &[Protocol::PumpFun], None).is_none());
    assert!(sdk_bridge::adapt_event(
        raw,
        None,
        123,
        &[],
        Some(&EventTypeFilter::exclude_only(vec![EventType::MeteoraAlphaVaultEscrowDeposit]))
    )
    .is_none());
    let mut disc = [228, 69, 165, 46, 81, 203, 154, 29, 43, 90, 49, 176, 134, 148, 50, 32];
    assert!(EventDispatcher::dispatch_inner_instruction(
        protocol.clone(),
        &disc,
        &body,
        EventMetadata::default()
    )
    .is_some());
    disc[0] ^= 1;
    assert!(EventDispatcher::dispatch_inner_instruction(
        protocol,
        &disc,
        &body,
        EventMetadata::default()
    )
    .is_none());
}
