# ASHUR M9 RPC and Wallet Specification Draft

**Status: Maintainer-approved specification draft; implementation not authorized.**

This document defines the security boundaries for JSON-RPC, WebSocket,
developer tooling, and wallet key management. Exact methods, schemas, quotas,
authentication, and key-provider APIs remain review items.

## 1. RPC transport

### 1.1 JSON-RPC

The candidate public transport is JSON-RPC 2.0 over HTTP.

Public methods may only:

- read canonical state;
- read finalized or recent blocks;
- read receipts;
- validate or submit an already constructed signed transaction;
- expose health and protocol-version metadata.

Public methods must not:

- sign transactions;
- expose private keys or seed phrases;
- execute shell commands;
- execute arbitrary VM code;
- mutate node state outside normal validation/mempool paths;
- disclose operator secrets.

### 1.2 WebSocket

WebSocket is limited to subscribed read and write-status events, subject to:

- authenticated or quota-limited connections;
- bounded frame size;
- bounded subscriptions per connection;
- bounded event backlog;
- explicit event type and cursor;
- disconnect/reconnect behavior;
- replay or lag policy.

WebSocket writes must pass the normal submit validation path. A WebSocket
connection must not become a signing or administrative channel.

### 1.3 Standard error model

All RPC errors require:

- stable JSON-RPC error code;
- public-safe message;
- optional structured category;
- no sensitive server internals;
- no private key material;
- deterministic malformed-input handling.

Exact codes and schemas are UNDECIDED.

## 2. Public read API direction

Candidate read categories:

- `chain.getStatus`
- `chain.getBlock`
- `chain.getHeight`
- `state.getAccount`
- `state.getRoot`
- `tx.getReceipt`
- `tx.getStatus`
- `tx.validate`

Candidate names are non-final. The complete method registry, pagination,
encoding formats, finality labels, cache behavior, and compatibility policy
require separate review.

Transaction submission may accept canonical signed bytes or a reviewed JSON
representation. It must always pass decode, chain, signature, nonce, fee,
limit, duplicate, and mempool validation.

## 3. Write path

```text
client
 -> JSON-RPC or WebSocket submit
 -> strict decode
 -> authenticate
 -> state-independent admission checks
 -> mempool or defined rejection
 -> status acknowledgment
 -> consensus/execution final status
```

RPC submission must not mark a transaction finalized until the consensus and
execution lifecycle defines that status.

Admission, inclusion, and finalization are separate statuses.

## 4. Administrative API

Admin methods must be separate from public RPC:

- authenticated;
- not enabled publicly by default;
- local socket or reviewed network boundary;
- least-privilege authorization;
- explicit audit log;
- no raw shell or arbitrary command execution;
- no private-key export;
- no transaction bypass.

Candidate admin operations require a separate threat model:

- node lifecycle;
- metrics;
- peer management;
- backup and restore;
- snapshot operations;
- configuration reload;
- emergency halt.

No admin method is approved merely because it exists in an RPC draft.

## 5. Wallet architecture

The wallet is a separate component from chain state and node RPC.

Candidate components:

1. key-provider abstraction;
2. address derivation;
3. transaction builder;
4. canonical encoder;
5. signing domain boundary;
6. approval display;
7. secure backup/recovery;
8. network policy;
9. transaction history/status.

The wallet must never send private keys to a node or RPC endpoint.

## 6. Production key storage

The candidate key-provider boundary supports:

- OS keychain;
- hardware security module or hardware wallet;
- external signer/plugin;
- test-only deterministic key source.

Requirements:

- production keys use a secure random source;
- key export is disabled by default;
- backup/recovery is reviewed and explicit;
- seed phrases are not logged or stored in ordinary config;
- signing policy is isolated from read-only dApp state;
- key material is never included in prompts, source, Git, or telemetry;
- key-provider failures fail closed;
- host process memory is not treated as durable storage.

The exact OS, HSM, plugin, encryption, and recovery format are UNDECIDED.

## 7. Signing UX

Before signing, the wallet must show:

- network/chain ID;
- sender;
- recipient;
- asset and amount;
- fee;
- nonce;
- transaction type;
- sub-account or delegation scope, if applicable;
- exact account impact;
- expiration and replay context, if approved.

Approval must be explicit. Automatic signing is prohibited unless a separately
reviewed delegated-key policy exists.

## 8. Sub-accounts

Sub-account behavior remains a wallet feature:

- main key signs the normal transaction;
- sub key cannot move assets;
- at most one permanent and one temporary sub key remains a proposal;
- dApp identity is separate from sub key;
- pending request and certificate rules remain in wallet specification.

Sub-account work must not create a new consensus transaction type or bypass
normal transaction authorization.

## 9. Developer tools

Candidate developer tools include:

- canonical byte inspector;
- signing test utility;
- transaction vector runner;
- local node status;
- RPC schema generator;
- replay and conformance tool.

Developer tools must:

- distinguish test and production networks;
- reject production key import through test seed helpers;
- avoid printing secrets;
- use fixed test vectors;
- disclose deterministic test-only keys.

## 10. Security gates

Implementation requires:

- RPC threat model;
- authentication and quota design;
- key-provider review;
- backup/recovery drill;
- HSM/keychain compatibility test;
- signing-screen red-team review;
- malformed RPC and WebSocket fuzzing;
- secret scanning;
- dependency review;
- independent wallet and API review.

