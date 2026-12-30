# ASHUR Pause and Resume State

**Status: Maintainer-directed pause.**

No M12 or further protocol implementation is authorized while this pause is active.
The current prototype build is preserved. Documentation and source must not change
without a new explicit resume instruction.

## 1. Implemented prototype milestones

The following are prototype-only capabilities, not production-ready blockchain
functionality:

| Area | State |
|---|---|
| Rust workspace | Valid virtual workspace plus primitives, storage, and execution crates |
| `ashur-primitives` | Accounts, Ed25519 prototype authentication, canonical transaction bytes, transaction IDs, sparse state root |
| `ashur-storage` | RocksDB account/treasury persistence, schema version, atomic batch, root verification |
| `ashur-execution` | In-memory sequential block execution, receipts, replay determinism, commitments |
| M5 specification | Block, transaction, receipt, parent, height and state-root draft |

No block, network, consensus, VM, wallet, archive, or testnet implementation is
considered complete or production-ready.

## 2. Documentation milestones drafted

- M6 TCP P2P and mempool protocol direction;
- M7 Tendermint-like BFT specification package;
- M8 native VM and pinned EVM specification boundaries;
- M9 RPC and wallet security boundaries;
- M10 archive protocol direction;
- M11 AAIP and sub-account specifications.

These drafts are specifications only unless a later instruction explicitly
authorizes implementation.

## 3. Dependency chain

Resume work in this order:

1. **Protocol freeze for primitives**
   - account creation;
   - zero and self-transfer;
   - fee and treasury policy;
   - canonical encoding compatibility;
   - signature domains.

2. **Receipt and block finalization**
   - approve remaining receipt fields;
   - approve error-code registry;
   - approve block wire encoding;
   - approve parent/block hash format;
   - approve genesis.

3. **State and storage**
   - approve sparse Merkle proof format;
   - approve RocksDB schema and migrations;
   - approve snapshot format;
   - add crash and power-loss recovery evidence.

4. **P2P and mempool**
   - approve frame magic and limits;
   - approve handshake domains and challenge format;
   - approve peer identity rotation;
   - approve discovery and quotas.

5. **Economics and consensus**
   - approve genesis supply and stake;
   - approve reward, unbonding and slashing;
   - approve epoch and validator-set transitions;
   - approve proposer and quorum arithmetic;
   - approve lock/unlock and timeout rules.

6. **VM**
   - approve native bytecode and gas;
   - pin an EVM implementation and fork;
   - approve state and identity mapping;
   - prohibit or specify cross-VM calls.

7. **RPC and wallet**
   - approve RPC method registry and authentication;
   - approve wallet derivation and certificate encodings;
   - approve key storage and backup;
   - implement no public signing API.

8. **Archive and ecosystem**
   - approve archive retention and challenges;
   - approve operator authority;
   - approve AAIP, AVCP, ASIP, ANPP and sub-account implementations separately.

9. **Testnet and mainnet gate**
   - independent audits;
   - adversarial testnets;
   - key ceremony;
   - governance and treasury approval;
   - incident and recovery runbooks;
   - reproducible release.

## 4. Current blockers

- no accepted protocol baseline for all primitive semantics;
- no finalized block wire format;
- no formal consensus or economic approval;
- no independent VM review;
- no production key management;
- no RPC/admin authentication approval;
- no archive retention or operator policy;
- no ecosystem protocol implementation approval;
- no independent audit or adversarial testnet.

## 5. Resume instruction

To resume, the maintainer must specify:

1. the exact milestone;
2. the approved scope;
3. the protocol decisions that may be used;
4. any human-approval gates that apply;
5. the acceptance tests required.

Until then, preserve all source and documentation and do not commit, push,
merge, release, or deploy.
