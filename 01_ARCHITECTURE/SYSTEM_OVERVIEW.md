# System architecture overview

ASHUR is planned as a modular Layer-1. Separate consensus, execution, state, networking, and storage so each can be independently specified and tested.

## Node layers
1. **Peer/network:** peer identity, protocol versioning, transport, rate limits, malformed-input rejection.
2. **Mempool/admission:** encoding, signature, chain ID, nonce, fee, duplicate, and size checks.
3. **Consensus:** block ordering and finality under the accepted BFT protocol.
4. **Execution:** deterministic application of ordered transactions.
5. **State/commitment:** account/contract state, receipts, canonical state root.
6. **Storage:** blocks, receipts, state, snapshots, crash-safe commits.
7. **RPC/API:** documented interfaces that cannot bypass validation.
8. **Operator services:** metrics, logs, health, backup and recovery.

## Execution environments
- Native ASHUR VM for native contracts.
- EVM environment using a maintained implementation such as `revm`, after its version, fork, precompiles, gas, and state mapping are pinned.
- No implicit synchronous cross-VM calls in v1.0. Cross-VM messages need explicit atomicity, fee, receipt, timeout, failure, and replay rules.

## Intended processing path
Client/peer → decode/authenticate → admission → consensus ordering → deterministic execution → receipts/state root → atomic persistence → finalized notification.

## Aspirational targets only
Earlier planning discussed 2–4 second block intervals, under-5-second finality, 100 initial validators and eventually 1,000+, and multiple independent archive copies. These are TARGETS, not guarantees or benchmark results. Validate under a documented network model, validator distribution, hardware, and workload.
