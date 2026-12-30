# Execution and virtual machines

## Native ASHUR VM — proposed
Deterministic bytecode; versioned format; specified types/memory; deterministic gas; bounded stack, memory, recursion and host calls; no host clock, filesystem, arbitrary network, or local randomness; capability-limited host functions; deterministic conformance vectors; explicit rollback/failure semantics.

## EVM — proposed
A maintained implementation such as `revm` is a candidate. Pin implementation/version, EVM fork schedule, precompiles, gas schedule, account/storage mapping, signatures, receipts, state mapping, and upgrade behavior.

## Isolation
Do not allow undocumented shared state or implicit cross-VM calls. Any later cross-VM messaging must specify atomicity, receipts, replay, timeouts, failure, and fee handling.

The M8 VM specification draft is maintained in `VM_SPECIFICATION_DRAFT.md`.
It defines review gates for the native VM and a later pinned `revm`
integration. No VM bytecode, gas schedule, fork, precompile, state mapping,
or cross-VM call is implemented or approved.
