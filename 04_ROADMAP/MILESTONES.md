# Development roadmap

Ordering proposal only. Each milestone needs acceptance criteria and maintainer approval.

## M0 — Workspace foundation (largely complete)
Rust workspace, primitives crate, toolchain, Git hygiene and core validation commands.

## M1 — Secure primitives (in progress)
Review Ed25519 and address derivation; prevent duplicate accounts; fix self-transfer semantics; specify fee accounting, zero-value and missing-recipient behavior; add atomicity/invariant tests. Acceptance: no known state mutation bug; checks/tests/Clippy pass; rules documented.

## M2 — Canonical encoding and transaction identity
Versioned byte encoder/decoder, transaction ID/domain, test vectors, malformed-input fuzzing. Acceptance: stable byte vectors and strict canonical rejection.

## M3 — Authenticated state
Formal invariants, select state commitment structure, deterministic roots/proofs. Acceptance: identical roots for identical transitions.

## M4 — Persistent storage
RocksDB, atomic batches, schema migrations, snapshots/restore, crash testing. Acceptance: snapshot + replay reproduces root.

## M5 — Blocks and sequential execution
Formal block/receipt format, deterministic executor, fee/resource settlement. Acceptance: replayable valid blocks, no partial commit on invalid block.

Status: protocol draft approved in `02_PROTOCOL/SEQUENTIAL_EXECUTION.md`;
implementation deferred until the draft's intentionally open error-code and
balance-delta encodings are finalized.

## M6 — P2P and mempool
Versioned peer protocol, admission bounds, gossip, duplicate handling, DoS defenses.

## M7 — PoS/BFT consensus testnet
Finalize and review BFT spec first; validator/stake/epoch model; proposals, votes, rounds and certificates; simulations and adversarial testnet. Human approval mandatory.

## M8 — VM environments
Native VM and pinned EVM configuration; deterministic gas; isolation and conformance vectors.

## M9 — RPC, wallet and developer tools
JSON-RPC/WebSocket, secure wallet, testnet faucet, docs and end-to-end tests.

## M10 — Archive network
Integrity challenges, receipts, repair and recovery; independent operators; retention/pruning policy.

## M11 — Advanced ecosystem
ASIP, ANPP, AAIP, AVCP, AAEP, smart accounts and governance; each gets a separate spec/threat model/tests.

## M12 — Testnet/mainnet readiness
Independent audits, adversarial testnet, approved genesis/tokenomics, key ceremonies, monitoring, incident response, recovery, governance and reviewed release. Mainnet is a readiness gate, not a calendar date.
