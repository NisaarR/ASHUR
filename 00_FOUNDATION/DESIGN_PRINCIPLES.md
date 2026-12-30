# Design principles and reusable patterns

## Protocol invariants
- Invalid transactions do not change state.
- Failed transitions leave no partial updates.
- Authorization is verifiable and replay protection explicit.
- Consensus inputs have canonical encodings.
- State transitions use checked arithmetic.
- Every committed block has a reproducible state commitment.
- Nodes validate protocol data, not trust in an RPC provider.
- Archive availability is separate from consensus validity.

## Patterns
### Validate → calculate → commit
Parse and authenticate input; check all preconditions; calculate every resulting value without mutation; then commit atomically.

### Deterministic ordering
Specify canonical key order and transaction order. Never let hash-map iteration or thread scheduling influence consensus.

### Domain separation
Use unique, versioned domains for signatures, transaction IDs, blocks, state leaves, internal nodes, and other cryptographic objects.

### Version everything
Version messages, transaction encodings, snapshots, VM configurations, and database schemas.

### Fail closed
Reject malformed, unknown, non-canonical, oversized, expired, or unverifiable data safely.

### Keep external services out of deterministic execution
AI, oracle, archive, and RPC outputs must be explicit inputs with verification rules; never let a network response directly determine a state transition.
