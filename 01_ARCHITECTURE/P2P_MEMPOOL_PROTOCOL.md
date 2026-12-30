# ASHUR P2P and Mempool Protocol Draft

**Status: Maintainer-approved specification draft.**

This document is not implemented protocol. It defines an M6 design scope for
versioned TCP peers and a transaction mempool. Exact peer-ID domains,
handshake fields, rate limits, discovery, and gossip propagation remain
UNDECIDED until separately reviewed.

## 1. Scope

M6 separates:

1. peer transport and framing;
2. authenticated peer handshake;
3. mempool admission;
4. bounded duplicate and replay handling;
5. gossip propagation;
6. peer abuse controls.

Consensus may not use peer gossip as transaction or block validity authority.
Receivers validate every canonical object locally.

## 2. Transport

### 2.1 TCP framing

Peers use TCP with a fixed, versioned frame header:

| Field | Width | Encoding |
|---|---:|---|
| protocol magic | 4 bytes | fixed bytes |
| frame version | 2 bytes | unsigned big-endian |
| message type | 2 bytes | unsigned big-endian |
| payload length | 4 bytes | unsigned big-endian |
| payload | variable | canonical message bytes |
| frame checksum | 32 bytes | SHA-256 of header and payload |

The exact protocol magic, maximum payload, message type registry, checksum
domain, and transport compatibility policy are UNDECIDED.

Frame data must be decoded before parsing message fields. Unknown versions,
unknown message types, oversized frames, truncated frames, non-canonical
lengths, and checksum mismatch must close or throttle the connection.

## 3. Peer identity

Peer identity uses Ed25519 in the specification direction:

1. both peers generate or hold a protocol Ed25519 keypair;
2. the initiator and responder exchange versioned hello messages;
3. each side signs a transcript containing both hello messages;
4. both sides verify the peer signature and key binding;
5. the connection remains active only if both identities verify;
6. peer identity is rotation-capable, but rotation rules are UNDECIDED.

The peer handshake must include:

- protocol version;
- supported feature flags;
- chain ID;
- nonce or challenge;
- peer public key;
- peer signature;
- timestamp policy or challenge-expiry field.

Exact domains, challenge encoding, feature flags, handshake timeout, key
rotation, replay window, and clock assumptions are UNDECIDED.

No private key leaves secure key storage. Peer identity must not be confused
with account addresses or validator identities.

## 4. Handshake lifecycle

```text
initiator TCP connect
  -> send versioned HELLO
  <- receive versioned HELLO
  -> verify chain/version/challenge
  -> send signed handshake proof
  <- receive signed handshake proof
  -> verify transcript
  -> emit authenticated READY
  <- receive authenticated READY
authenticated traffic
```

A peer must reject handshake messages that are too large, repeat an accepted
challenge, arrive after timeout, or use unsupported protocol versions.

## 5. Mempool admission

Admission is distinct from consensus inclusion and finalization.

An admitted transaction must pass, in order:

1. frame and canonical encoding limits;
2. supported transaction version;
3. chain ID;
4. Ed25519 sender/public-key binding;
5. signature verification;
6. fee and size policy;
7. nonce and balance state check;
8. transaction-ID duplicate check;
9. chain-specific replay/eviction policy.

Mempool rejection must distinguish:

- malformed encoding;
- unsupported version;
- wrong chain;
- invalid public key;
- invalid signature;
- wrong nonce;
- insufficient funds;
- duplicate transaction;
- capacity exceeded;
- fee policy rejected;
- state temporarily unknown;
- internally invalid size or arithmetic.

Numeric error codes and exact fee policy are UNDECIDED.

## 6. Transaction-ID and duplicate handling

The existing M2 transaction ID is SHA-256 of the canonical signed transaction
plus public key and signature.

The mempool must maintain a bounded transaction-ID set:

- accepted candidates remain tracked while eligible;
- duplicates are rejected;
- included transactions remain tracked for the replay window;
- confirmed transactions are distinguished from merely admitted or included;
- eviction must be deterministic and size/nonce-policy bounded.

Eviction order and replay retention duration are UNDECIDED.

## 7. Gossip

Gossip is best-effort propagation of already validated objects.

Rules:

- validate before forwarding;
- never forward malformed or oversized objects;
- deduplicate by transaction or block ID;
- bounded fanout;
- bounded per-peer and global queues;
- random or deterministic selection policy must be separately specified;
- retransmission and TTL values require explicit bounds;
- consensus does not depend on archive or gossip availability.

## 8. Backpressure and DoS resistance

Required controls:

- maximum TCP connection count;
- maximum authenticated/unauthenticated connections;
- per-peer frame and byte quotas;
- aggregate mempool bounds;
- maximum transaction count and transaction size;
- handshake timeout;
- idle connection timeout;
- bounded work queues;
- bounded signature-verification jobs;
- malformed-message ban or throttling policy;
- metrics and operator-visible peer state.

Exact values are UNDECIDED and must have an attack model and benchmark evidence.

## 9. Discovery

Discovery is UNDECIDED. It must not allow self-described peer metadata to become
authority. Candidate mechanisms must resist Sybil amplification and eclipse
attack, including DNS seeds, bootstrap nodes, peer exchange, and NAT behavior.
No discovery mechanism is approved by this draft.

## 10. Bounded state machine

```text
TCP_NEW
  -> TCP_HANDSHAKING
  -> PEER_AUTHENTICATED
  -> PEER_READY
  -> PEER_CLOSING
TCP_NEW/handshaking/ready
  -> peer-throttled or peer-banned
  -> TCP_CLOSING
```

Only `PEER_READY` peers may exchange gossip payloads. A protocol violation
causes local rejection and bounded peer action.

## 11. Required tests

- truncated, oversized, unknown-version, and unknown-type frames;
- checksum mismatch;
- handshake challenge replay;
- wrong chain or wrong protocol version;
- wrong peer signature;
- peer identity rotation or stale identity;
- duplicate transaction ID;
- nonce replay;
- insufficient funds;
- admission then execution state change;
- malformed peer input under high load;
- bounded queue overflow;
- disconnect/reconnect behavior;
- gossip duplicate suppression;
- reconnect and mempool eviction determinism.

## 12. Out of scope

- consensus ordering;
- validator certificates;
- block gossip finality rules;
- RPC;
- discovery final format;
- exact DoS limits;
- peer/transaction size benchmarks;
- production key storage;
- NAT traversal;
- mainnet bootstrap.
