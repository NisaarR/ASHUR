# Sequential Execution and Block Prototype

**Status: Maintainer-approved implementation specification draft.**

This document specifies the deterministic, sequential execution prototype for M5. It
does not finalize consensus, proposer selection, commit certificates, timestamps,
gas, or production economics.

## 1. Execution scope

A block prototype contains an ordered list of transactions. Independent nodes apply
those transactions in the listed order to the same parent state. The executor does
not select transactions or determine finality.

The existing prototype rules apply:

- duplicate account creation is rejected;
- zero-value transfers are rejected;
- absent recipients are rejected;
- self-transfer deducts only the fee;
- the fee is credited to the prototype treasury account;
- replay uses the per-account nonce;
- invalid transactions do not mutate state.

The treasury fee behavior is prototype-only. It is not a finalized tokenomics
policy.

## 2. Block fields

The M5 block prototype has these fixed fields:

| Field | Width | Encoding |
|---|---:|---|
| version | 2 bytes | unsigned big-endian |
| chain ID | 8 bytes | unsigned big-endian |
| height | 8 bytes | unsigned big-endian |
| parent hash | 32 bytes | raw SHA-256 output |
| ordered transaction commitment | 32 bytes | domain-separated SHA-256 commitment |
| receipt commitment | 32 bytes | domain-separated SHA-256 commitment |
| state root | 32 bytes | sparse Merkle root |

The block has no timestamp, proposer, vote, or commit-certificate field. Those
objects belong to the later consensus specification and must not be fabricated in
M5.

The transaction list is replayed from the parent state. The ordered transaction
commitment is over canonical transaction bytes in list order. A block with
duplicate transaction IDs is invalid.

## 3. Domain separation

The following domains are reserved and versioned:

- `ASHUR/BLOCK/V1\0`
- `ASHUR/TRANSACTION_LIST/V1\0`
- `ASHUR/RECEIPT/V1\0`
- `ASHUR/RECEIPT_LIST/V1\0`

Existing signing, address, transaction-ID, and state domains remain unchanged.

## 4. Canonical block hash

The prototype block hash is:

```text
SHA256(
  ASHUR/BLOCK/V1\0 ||
  version_be16 ||
  chain_id_be64 ||
  height_be64 ||
  parent_hash ||
  ordered_transaction_commitment ||
  receipt_commitment ||
  state_root
)
```

This is a prototype hash definition, not a finalized consensus block encoding.

## 5. Ordered transaction commitment

Build the ordered transaction commitment over all canonical transaction bytes:

```text
SHA256(
  ASHUR/TRANSACTION_LIST/V1\0 ||
  transaction_count_be64 ||
  length_be32(transaction_1) ||
  canonical_transaction_1 ||
  ...
)
```

The transaction length must be exactly `210` bytes in M2. The count is the number
of entries in the block. The decoder must reject:

- unknown block or transaction versions;
- wrong chain ID;
- transaction count overflow;
- duplicate transaction IDs;
- canonical transaction lengths other than `210`;
- a transaction commitment that does not match its ordered list.

## 6. Receipts

Each attempted transaction produces exactly one fixed receipt:

| Field | Width | Encoding |
|---|---:|---|
| transaction ID | 32 bytes | existing M2 transaction ID |
| success | 1 byte | `1` success, `0` failure |
| fee | 16 bytes | unsigned big-endian |
| error code | 4 bytes | unsigned big-endian |

Balance-delta fields are omitted in the approved M5 prototype. The receipt
contains only:

- transaction ID;
- success/failure;
- fee;
- numeric error code.

No gas field is included because the native VM gas model is not specified. No
events or return data are included because the execution environment is not
defined.

The success receipt is fixed to error code `0`. Failure receipts use a
domain-stable repository error-code map. Error codes must be explicitly allocated
and tested before this draft becomes protocol-final.

## 7. Receipt commitment

The receipt commitment is:

```text
SHA256(
  ASHUR/RECEIPT_LIST/V1\0 ||
  receipt_count_be64 ||
  receipt_1 ||
  receipt_2 ||
  ...
)
```

The receipt list has exactly one receipt for each attempted transaction. Its
encoding is rejected if it cannot be replayed identically.

## 8. Parent hash and height

The parent hash is the prototype block hash of the previous block. The genesis
parent hash is all-zero bytes. The exact genesis format remains M12/consensus
material.

Height is an unsigned 64-bit integer. A candidate block is valid only if it has
the exact parent and `height == parent_height + 1`, with checked arithmetic.
Overflow rejects the block.

## 9. Sequential execution algorithm

```text
1. validate block version, chain ID and exact height;
2. authenticate or verify every canonical transaction;
3. recompute the ordered transaction commitment;
4. clone or stage the parent state;
5. for each transaction in list order:
   a. validate and apply against staged state;
   b. produce exactly one receipt;
6. recompute the receipt commitment;
7. recompute the staged state root;
8. commit staged state and metadata atomically only after every structure check;
9. return the block hash and receipt commitment.
```

Any structural or replay failure rejects the complete block. No partial state
mutation or partial receipt list is allowed.

A failed transaction does not stop a block prototype unless the block is structurally
invalid. Transaction failure is recorded in the receipt and state transitions must
remain atomic for that transaction.

## 10. Required acceptance tests

- same parent and ordered transactions produce the same state root;
- replayed block produces the same state root and receipt commitment;
- transaction order changes the resulting block commitment;
- wrong chain ID rejects the block;
- wrong height rejects the block;
- wrong parent rejects the block;
- duplicate transaction ID rejects the block;
- malformed canonical transaction rejects the block;
- one invalid transaction creates exactly one failure receipt;
- invalid transactions produce no partial state mutation;
- overflow in height, fee, balance or nonce rejects safely;
- receipt commitment is deterministic;
- block commit is atomic.

## 11. Out of scope

- PoS or BFT ordering;
- validator/proposer rules;
- vote certificates;
- gas and VM execution;
- block timestamps;
- fork choice;
- mempool;
- P2P transport;
- genesis economics;
- final fee split beyond the prototype treasury rule;
- persistence schema migrations.
