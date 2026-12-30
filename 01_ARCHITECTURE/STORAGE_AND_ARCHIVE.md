# Storage and archive architecture

## Three roles
1. **Validator/full node:** current state, consensus data, recent blocks/receipts, and role-specific history.
2. **Data availability:** retrievability and verification of finalized block data, with an explicit retention model.
3. **Archive network:** independent operators aiming for long-term historical retention.

## Proposed components
- RocksDB for node-local chain/state data.
- Atomic batches, durable commit markers, schema versions/migrations.
- Zstandard-compressed snapshots.
- Content-addressed storage for immutable large data.
- Merkle commitments and integrity checks.
- PostgreSQL may store archive registry/monitoring metadata, not canonical consensus state.
- Signed receipts, periodic challenges, repair and verified recovery.

## Replication proposal
A starting target discussed was three independently verified copies across different operators/failure domains (for example one project-operated plus two community archives). This is a target, not proof of perpetual availability. A signed receipt proves an assertion, not permanent retention. Consensus must never depend on archive nodes.

The complete M10 archive protocol draft is maintained in
`ARCHIVE_PROTOCOL_DRAFT.md`. It retains the three-copy target as a goal only;
retention, challenge intervals, repair windows, operator registry, and
economics remain separate decisions.

## Tentative parameters — NOT APPROVED
Earlier draft values: 30 days recent validator data; full snapshot every 10,000 blocks; incremental snapshot every 1,000 blocks; permanent historical retention target via hybrid archive. Do not implement without maintainer approval and recovery analysis.

Required recovery tests: restore snapshot, replay blocks to same root, detect corrupted chunks, repair from independent replica, power-loss during commit, reject invalid/incompatible snapshots. Do not prune merely because archive receipts exist.
