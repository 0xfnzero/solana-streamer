# solana-streamer v8.0.0

December 14, 2026.

## Changes

Pin sol-parser-sdk 0.13.0. Add `Protocol::MeteoraAlphaVault` and `DexEvent::MeteoraAlphaVaultEscrowDepositEvent`, forwarding the official executed deposit fields and metadata. Support protocol and event filters, program lookup, direct event-CPI dispatch and a dedicated subscription example. No RPC is added to parsing.

SOL wrapping is not another deposit; `amount` is the executed deposit in raw token units, not `max_amount`. ShredStream cannot confirm execution amounts.

## Migration

Upgrade direct sol-parser-sdk dependencies to 0.13.0 alongside solana-streamer-sdk 8.0.0. Handle the new variants in exhaustive `Protocol`, `ProtocolType`, `EventType` and `DexEvent` matches. New enum variants are appended to preserve existing serialization ordinals. Resolve deposit mint/decimals separately before formatting amounts.

## Validation

Library and Alpha Vault bridge tests, parser backend checks and subscription example compilation are validated before publication. No live mainnet Alpha Vault deposit was captured or broadcast for this release.

---

# solana-streamer v7.0.0

Released December 2, 2026.

## Changes

Pin sol-parser-sdk 0.12.0 and forward quote_transfer_fee and block0_fee into Pump trade callbacks. Preserve creator_fee_unclaimed and execution fees during event merging. Forward block0_fee in post-complete buy events. No RPC is added to parsing.

## Migration

Upgrade direct sol-parser-sdk dependencies to 0.12.0 alongside solana-streamer-sdk 7.0.0. New public event fields require updating struct literals or using Default; legacy JSON defaults the new fees to zero. block0_fee is a portion of fee, not an additional charge.

## Validation

Rust library and integration tests passed (108 tests), including fee forwarding, event merging, legacy JSON compatibility and captured transaction replay. Live provider subscriptions were not exercised and no transaction was broadcast.
