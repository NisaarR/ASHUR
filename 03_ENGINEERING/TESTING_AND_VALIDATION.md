# Testing and validation strategy

## Required checks
```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## State tests
Success; invalid key/signature; wrong chain; wrong nonce/replay; insufficient funds; overflow/underflow; duplicate account; self-transfer; absent recipient; zero-value transfer; complete failure atomicity.

## Serialization tests
Exact byte vectors; truncated/oversized/malformed input; non-canonical encoding; unknown versions; domain separation; round-trip; cross-implementation compatibility.

## Consensus/storage tests (future)
Duplicate/delayed/reordered/conflicting messages; Byzantine/offline validators; crash during persistence; snapshot restore and replay; identical state root; migration and recovery.

Use property-based tests, fuzzing, differential testing and deterministic replay where appropriate. Tests do not replace threat modeling, independent review or external audits. Never claim a command passed unless its output was observed.
