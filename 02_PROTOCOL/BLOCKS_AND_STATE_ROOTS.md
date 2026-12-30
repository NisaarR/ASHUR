# Blocks, receipts and state commitments

**Not implemented.** Candidate block fields: protocol version, chain ID, height, parent hash, proposer, consensus-defined timestamp, ordered transaction commitment/data, receipt commitment, state root, and commit certificate/reference. Exact fields and encoding are UNDECIDED.

Choose an authenticated data structure (for example a sparse Merkle tree or another authenticated map) only after comparing update cost, proof size, complexity and implementation risk. Specify canonical key/value encoding and domain separation for leaves, internal nodes, empty nodes and root context.

Receipts need deterministic success/failure, gas, fee, events/logs, return-data commitment and error codes. Independent nodes must reproduce the same block hash and state root; invalid blocks must not be committed; replay/restart must reproduce the root.

An M5 draft for sequential execution, block fields, parent/hash rules, and receipt
commitments is maintained in `SEQUENTIAL_EXECUTION.md`. It is an implementation
specification draft, not a consensus-final protocol.
