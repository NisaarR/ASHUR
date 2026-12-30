# ASHUR M7 PoS/BFT Consensus Specification Package

**Status: Maintainer-approved specification draft; implementation prohibited until review.**

This package is not a consensus implementation. It proposes a
Tendermint-like, two-phase voting-round direction. Safety and liveness remain
UNPROVEN until formal review and adversarial simulation.

## 1. Trust and safety assumptions

The target model assumes:

- less than one-third of active stake is Byzantine;
- authenticated channels or authenticated peer identities;
- partial synchrony after an unknown global stabilization time;
- eventual message delivery for liveness;
- validators can observe their own key state and local clock;
- cryptographic signatures are unforgeable;
- duplicate and equivocation evidence is objectively verifiable.

These assumptions require separate formal analysis and must be repeated in
mainnet activation documents.

## 2. Participants

An epoch active-validator set contains:

| Field | Meaning |
|---|---|
| validator ID | 32-byte Ed25519-derived identity |
| stake | consensus-approved stake value |
| voting power | deterministic stake-to-power mapping |
| consensus key | Ed25519 signing key |
| status | active, jailed, unbonding, or inactive |

Validator registration, minimum stake, withdrawal, unbonding, custody, and
rotation are an economics/specification separate from this package.

## 3. Epoch model

- epochs use fixed, protocol-defined block and validator-set boundaries;
- validator-set snapshot is derived only from finalized state;
- epoch transition is atomic;
- an active set cannot change inside an epoch;
- stake changes become effective in the next snapshot;
- no local clock determines epoch membership.

Exact epoch length and transition offset are UNDECIDED.

## 4. Round structure

For each height, a round proceeds through:

```text
NEW_HEIGHT
  -> PROPOSE
  -> PREVOTE
  -> PRECOMMIT
  -> COMMIT_CERTIFICATE
  -> FINALIZED_HEIGHT
```

Each round has:

- height;
- round;
- validator set snapshot;
- step;
- timeout;
- locked block/value;
- valid block/value;
- quorum certificate.

## 5. Proposer selection

Proposer selection must be deterministic from:

- height;
- round;
- epoch snapshot;
- stake-weighted validator-set policy.

Local randomness, wall clocks, thread scheduling, and external APIs are forbidden
inputs. The exact deterministic shuffle/priority formula and stake-to-power mapping
are UNDECIDED and require independent review.

## 6. Proposal validity

A proposal is valid only if it contains:

- protocol version;
- chain ID;
- height;
- round;
- proposer identity;
- parent block hash;
- parent state root;
- ordered transaction commitment;
- receipt commitment;
- state root;
- proposal signature;
- optional lock or valid-round reference.

Parent, height, encoding, canonicality, execution, and state-root validity are
validated locally. A proposal signature alone does not make a block valid.

## 7. Vote types

Three vote types are distinguished:

1. proposal;
2. prevote;
3. precommit.

Each vote signs a domain-separated message containing:

- domain and consensus version;
- chain ID;
- height;
- round;
- step;
- block/value hash;
- validator ID;
- epoch ID.

NIL votes are explicit. They are not interchangeable with votes for a block hash.

Vote encoding, signature format, maximum size, and cache limits are UNDECIDED
until M2-compatible signing rules and an independent crypto review are complete.

## 8. Quorum

Two quorum thresholds are required:

- more than two-thirds of active voting power: commit quorum;
- more than one-third of active voting power: lock/recovery evidence threshold.

The exact integer comparison must avoid floating-point arithmetic and rounding.
All thresholds use checked integer arithmetic and the canonical stake-to-power
representation.

Duplicate votes from the same validator in the same height/round/step count once.
Conflicting votes for different values are equivocation evidence.

## 9. Commit certificates

A commit certificate contains:

- height;
- round;
- block hash;
- epoch ID;
- ordered validator signatures or a reviewed canonical aggregate encoding;
- voting-power or stake metadata required for verification.

A block can be finalized only after the certificate is complete and independently
verified. Certificate signatures must cover the exact block hash and height.

Aggregate signature format is UNDECIDED.

## 10. Locking and unlocking

A validator may lock on a value after a valid first-stage quorum.

Rules:

- do not precommit a conflicting value while locked, except under an approved
  protocol unlock rule;
- round timeout does not automatically erase a lock;
- lock/unlock is height- and round-specific;
- lock evidence must include quorum provenance;
- conflicting valid commit certificates trigger a safety halt procedure.

The precise unlock condition requires formal review before implementation.

## 11. Round changes

On timeout or a non-productive round:

1. validator broadcasts an explicit round-change signal;
2. a quorum of round-change evidence permits transition;
3. the new round inherits applicable locks;
4. proposals and votes must use the new round;
5. stale height/round messages are rejected or cached only with bounded limits.

Timeout periods must be deterministic and bounded. The exact timeout growth
policy is UNDECIDED.

## 12. Equivocation

Objectively provable offenses include:

- two prevotes for different values in the same height and round;
- two precommits for different values in the same height and round;
- proposal plus conflicting proposal signatures in the same height and round;
- conflicting duplicate commit/vote data.

Evidence must contain:

- height;
- round;
- validator identity;
- conflicting signed messages;
- canonical encoding;
- epoch context.

No self-incrimination or peer claim is sufficient evidence. Slashing parameters,
evidence retention, challenge period, and jail policy require economics approval.

## 13. Safety halt

If conflicting valid commit certificates or contradictory finalized state exist:

- halt local consensus activity;
- persist the conflicting evidence atomically;
- notify operators;
- do not automatically fork or overwrite state;
- require reviewed incident recovery.

The exact incident authority and recovery procedure are UNDECIDED.

## 14. Required formal and adversarial evidence

Before implementation, produce:

- safety proof or independently reviewed argument;
- liveness assumptions and proof sketch;
- lock/unlock state machine;
- equivocation proofs;
- validator-set transition analysis;
- random/adversarial delivery simulation;
- Byzantine proposer, voter, and offline-validator scenarios;
- conflicting-certificate halt test;
- replay/restart test;
- cross-implementation test vectors.

## 15. Implementation gates

Implementation may start only after:

1. formal approval of this specification;
2. approval of stake/economics separately;
3. crypto audit of domains and signatures;
4. quorum and lock arithmetic review;
5. independent implementation review;
6. adversarial testnet acceptance.

No source, genesis, slash, or validator-set code is authorized by this draft.

