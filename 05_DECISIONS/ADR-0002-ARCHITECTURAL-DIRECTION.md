# ADR-0002: Modular Layer-1 architecture direction

- **Status:** Proposed direction; detailed subsystem specifications remain open.
- **Direction:** Rust modular Layer-1, account state, PoS/BFT finality, native VM, isolated EVM compatibility, deterministic execution, RocksDB node storage, RPC, and separate archive network.
- **Reason:** Clear boundaries allow components to be specified and tested independently.
- **Consequences:** Define module interfaces and protocol rules before large implementation. No empty scaffolding or unreviewed consensus.
- **Deferred:** BFT details, economics, VM semantics, bridges, privacy, archive guarantees and final performance targets.
