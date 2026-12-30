# Deterministic parallel execution

**Proposed; do not implement before a correct sequential reference exists.**

Candidate flow: canonical ordered transactions → declared read/write sets → deterministic conflict graph → parallel scheduling → deterministic merge → conflict detection/re-execution → fee/gas settlement → state root.

Invariant: same parent state and ordered transaction list must produce exactly the same final state, state root, receipts, logs, gas and failures regardless of worker count, scheduling, hardware or timing.

Required tests: sequential-vs-parallel differential tests; random and adversarial workloads; conflicts/hot accounts; cross-architecture replay; retry limits; reproducible benchmarks with disclosed hardware and methodology. Never claim TPS without evidence.
