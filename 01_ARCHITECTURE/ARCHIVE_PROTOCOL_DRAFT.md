# ASHUR M10 Archive Protocol Specification Draft

**Status: Maintainer-approved specification draft; implementation not authorized.**

Consensus validity must never depend on archive nodes. Archive operators provide
independent historical retention and retrieval, with signed assertions and
auditable repair records.

## 1. Roles

### 1.1 Validator/full node

Retains:

- finalized recent blocks;
- consensus metadata required for validation;
- current and recent state;
- role-specific receipts;
- crash-safe local data.

### 1.2 Data-availability role

Ensures finalized block data can be retrieved and verified for an explicit
window. It is distinct from archive permanence.

### 1.3 Archive operator

Targets long-term retention of approved historical chunks. It must not become
canonical consensus authority.

## 2. Object model

All archive objects use content addressing:

- block chunk;
- receipt chunk;
- state snapshot;
- snapshot index;
- repair receipt;
- challenge evidence;
- operator identity.

The exact chunk format, compression, maximum chunk size, and snapshot manifest
encoding are UNDECIDED.

An archive object must include:

- protocol version;
- chain ID;
- content ID;
- byte length;
- canonical commitment;
- creation epoch;
- operator signature;
- optional encryption or access metadata.

Encryption must not prevent integrity verification.

## 3. Content addressing

Candidate content ID:

```text
SHA256(ASHUR/ARCHIVE_OBJECT/V1\0 || canonical_header || canonical_body)
```

The exact domain and header are UNDECIDED. Hashing chunk bytes alone is not
proposed as a proof of operator possession or successful retention.

## 4. Replication target

The starting target is three independently operated copies across separate
failure domains. This is an availability target, not:

- a permanent storage guarantee;
- Byzantine data availability;
- proof of custody;
- consensus validity evidence.

Exact operator diversity, geography, independence evidence, and inclusion
criteria require review.

## 5. Retention policy

The protocol must define:

- permanent, recent, and prunable classes;
- retention start and end heights;
- snapshot frequency;
- incremental snapshot frequency;
- pruning authorization;
- archive coverage by height;
- incompatible snapshot rejection;
- operator exit and handoff rules.

Earlier tentative values, including 30-day recent data and full snapshots every
10,000 blocks, are NOT approved.

## 6. Integrity challenges

An integrity challenge contains:

- operator identity;
- chain ID;
- requested content ID;
- challenge nonce;
- request height/time;
- response deadline;
- challenge signature.

The operator response includes:

- complete or proof-verifiable object bytes;
- signature;
- content commitment;
- response timestamp policy;
- node or operator attestation.

Exact challenge interval, sample size, timeout, response domain, and reward
penalty model are UNDECIDED.

A challenge receipt proves an assertion at a point in time only. It does not
prove perpetual retention.

## 7. Repair

When corruption or loss is detected:

1. mark the chunk unavailable or corrupted;
2. stop advertizing it as healthy;
3. select independent replicas;
4. verify content commitment;
5. recover and stage the chunk;
6. atomically register repaired content;
7. issue a signed repair receipt.

Repair must preserve the original content ID. A corrupted chunk must never
silently change the content ID or canonical object.

## 8. Verification

Archive retrieval must verify:

- object version;
- chain ID;
- content length;
- canonical commitment;
- operator signature;
- snapshot compatibility;
- state/root replay where applicable;
- chunk ordering;
- duplicate/collision handling.

An archive receipt must not bypass canonical state verification.

## 9. Snapshots

Snapshot requirements:

- versioned manifest;
- state and block metadata;
- deterministic chunk order;
- Merkle or existing state commitment;
- snapshot height/root;
- checksum/chunk commitment;
- migration compatibility;
- signed operator metadata;
- restore verification.

Restore must:

- reject unknown schema;
- detect corrupted chunks;
- replay blocks to the recorded root;
- reject incompatible or incomplete snapshots;
- atomically replace or stage state.

## 10. Operator identity

An archive operator identity must be:

- separate from account and validator identity;
- explicitly registered or reviewed;
- key-rotatable;
- bounded in authority;
- accountable for signed assertions;
- revocable under a reviewed incident process.

No global operator registry or authority is approved.

## 11. Availability and consensus

Archive availability is independent of consensus finality.

No consensus proposal or commit may require:

- archive retrieval;
- challenge success;
- archive operator signature;
- archive liveness;
- archive majority.

A client may use archive history but must verify it independently.

## 12. Security and abuse model

Controls include:

- operator Sybil resistance;
- bounded challenges;
- bounded retrieval/repair work;
- signed advertisements;
- replay protection;
- namespace isolation;
- delayed or stale data detection;
- operator compromise process;
- malicious chunk rejection.

## 13. Required tests

- snapshot restore and replay to identical root;
- corrupted chunk detection;
- independent replica repair;
- power loss during commit;
- incompatible snapshot rejection;
- challenge timeout;
- stale challenge replay;
- false operator advertisement;
- operator key compromise/rotation;
- archival pruning boundary;
- consensus execution without archive availability;
- repair and recovery audit log.

## 14. Out of scope

- permanent availability guarantee;
- consensus dependence on archives;
- archive token economics;
- reward or slashing parameters;
- exact retention values;
- challenge frequency;
- operator geography;
- global governance authority.

