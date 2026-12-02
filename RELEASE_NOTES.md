# solana-streamer v7.0.0

Released December 2, 2026.

## Changes

Pin sol-parser-sdk 0.12.0 and forward quote_transfer_fee and block0_fee into Pump trade callbacks. Preserve creator_fee_unclaimed and execution fees during event merging. Forward block0_fee in post-complete buy events. No RPC is added to parsing.

## Migration

Upgrade direct sol-parser-sdk dependencies to 0.12.0 alongside solana-streamer-sdk 7.0.0. New public event fields require updating struct literals or using Default; legacy JSON defaults the new fees to zero. block0_fee is a portion of fee, not an additional charge.

## Validation

Rust library and integration tests passed (108 tests), including fee forwarding, event merging, legacy JSON compatibility and captured transaction replay. Live provider subscriptions were not exercised and no transaction was broadcast.
