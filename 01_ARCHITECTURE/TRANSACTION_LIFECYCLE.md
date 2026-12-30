# Transaction lifecycle

1. Client constructs transaction with a network/chain identifier.
2. Client encodes using the canonical versioned format.
3. Sender signs a domain-separated signing message.
4. Node parses under strict size/canonicality limits.
5. Node checks version, chain ID, key/address binding, and signature.
6. Node checks nonce, balance, fee policy, limits, and duplicate transaction ID.
7. Mempool admits/rejects with defined errors.
8. Consensus orders transactions.
9. Execution validates again against the block parent state.
10. Node computes deterministic receipts and state root.
11. Consensus commits the block under the agreed certificate rules.
12. Storage atomically persists finalized block and state.

Admission is not final validation: state may change between mempool admission and block execution. Mempool accepted, included, and finalized are distinct statuses.

## Atomicity pattern
Validate and compute every new value before mutation. Future database storage must use an atomic batch or reviewed crash-safe commit protocol. Failure means no partial state change.
