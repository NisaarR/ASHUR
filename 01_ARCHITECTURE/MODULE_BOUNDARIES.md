# Module boundaries (future layout)

Do not create all these crates immediately. Extract a crate only when a real API boundary and tests exist.

| Future module | Responsibility | Must not own |
|---|---|---|
| `ashur-primitives` | Protocol types/value objects | DB, network, secret storage |
| `ashur-crypto` | Crypto wrappers, domains, key/address operations | Token policy |
| `ashur-serialization` | Canonical versioned codecs | Business rules |
| `ashur-state` | Deterministic state invariants/transitions | P2P concerns |
| `ashur-storage` | RocksDB, batches, schemas, snapshots | Transaction policy |
| `ashur-execution` | Block/transaction execution | Validator selection |
| `ashur-vm` | Native VM runtime and host interface | P2P concerns |
| EVM adapter | Pinned EVM integration/configuration | Native VM internals |
| `ashur-consensus` | Validators, proposals, votes, certificates | Arbitrary RPC input |
| `ashur-network` | Peer protocol and transport | Direct state mutation |
| `ashur-rpc` | Public/admin APIs | Bypass of validation |
| `ashur-node` | Process wiring and lifecycle | Reimplementation of core rules |

Prefer dependencies pointing toward small stable protocol primitives. Avoid circular dependencies.
