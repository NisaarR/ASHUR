# Status register — re-check source before coding

This snapshot reflects user-provided terminal output and code in this conversation; it may become stale.

| Area | Status | Evidence / requirement |
|---|---|---|
| Rust workspace and `ashur-primitives` | IMPLEMENTED | Initial workspace and crate exist. |
| In-memory account/state model | IMPLEMENTED (prototype) | Basic balance/nonce transitions. |
| Ed25519 signed transaction | IMPLEMENTED (prototype) | `ed25519-dalek`; verify with source. |
| SHA-256 address derivation | IMPLEMENTED (prototype) | Domain-prefixed public-key hash. |
| Chain-ID-bound signing bytes | IMPLEMENTED (prototype) | Chain ID and transaction fields signed. |
| Unit tests | IMPLEMENTED (prototype) | User reported 8 passing. |
| Clippy/check | IMPLEMENTED (prototype) | User reported success for that revision. |
| Duplicate account protection | NEEDS VERIFICATION/FIX | Previous `create_account` overwrote existing entry. |
| Self-transfer semantics | NEEDS VERIFICATION/FIX | Previous check required amount + fee, though only fee was deducted. |
| Fee destination/accounting | UNDECIDED | Debit exists; burn/reward/treasury split undefined. |
| Canonical wire encoding | NOT IMPLEMENTED | Exact byte format and rejection rules needed. |
| Transaction ID | NOT IMPLEMENTED | Domain-separated hash over defined canonical data needed. |
| Production key management | NOT IMPLEMENTED | Test keys are not production wallet design. |
| Human-readable native addresses | PROPOSED | `ash1...` Bech32m; test `tash1...`; dev `dash1...`; not implemented. |
| State root | NOT IMPLEMENTED | Commitment structure and proof format needed. |
| RocksDB persistence | PROPOSED | Not yet implemented. |
| Blocks, receipts, mempool, P2P | NOT IMPLEMENTED | Specs and implementation needed. |
| PoS/BFT consensus | PROPOSED | Formal safety/liveness protocol required. |
| Native VM / EVM | PROPOSED | Semantics, gas, configuration, isolation required. |
| Parallel execution | PROPOSED | Sequential reference must come first. |
| Archive network | PROPOSED | Retention, challenge, repair, and recovery required. |
| RPC, wallet, mainnet | NOT IMPLEMENTED | Do not claim launch readiness. |

## Open issues in primitives
1. Reject duplicate account creation without overwriting balance.
2. Correctly specify and test self-transfer semantics.
3. Define fee destination and conservation/accounting rules.
4. Define zero-value transfer behavior.
5. Define absent-recipient creation policy.
6. Add canonical encoding and vectors before transaction IDs.
7. Ensure no panic path is reachable from untrusted input.
8. Add fuzz/property tests after parsers exist.
9. Separate deterministic test keys from production key generation.
10. Preserve atomicity when persistent storage is introduced.
