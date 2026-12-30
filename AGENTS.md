# ASHUR — Project Bible Agent Rules

This file supplements the repository-root `AGENTS.md`. Follow the stricter security rule if instructions conflict.

## Before every task
1. Read repository-root `AGENTS.md` and this Bible's relevant documents.
2. Inspect `git status`, source, tests, workspace manifests, and recent commits.
3. Preserve all uncommitted user work. Never reset, clean, or overwrite it.
4. Identify whether the task changes protocol-visible behavior.

## Source-of-truth order
1. Explicit maintainer instruction for the current task.
2. Accepted ADRs and finalized protocol specifications.
3. Current source and tests for what is actually implemented.
4. This Bible's proposals and roadmap.
5. Agent assumptions (never use assumptions to settle protocol rules).

If specification and source disagree, report the mismatch; do not silently choose.

## Mandatory engineering rules
- Work in small, reviewable milestones.
- Do not implement the entire chain in one task.
- Do not create empty crates just to match a diagram.
- Implement real functionality, not fake or hardcoded success paths.
- Test positive, negative, boundary, atomicity, determinism, and regression behavior as applicable.
- Run formatting, checks, tests, and Clippy; report exact observed results.
- Never claim production security, performance, decentralization, permanence, novelty, audit, or formal verification without evidence.
- Do not commit, push, merge, deploy, or release unless explicitly instructed.

## Determinism
Consensus-affecting code must not depend on local time, local environment, nondeterministic randomness, floating-point differences, unordered iteration, platform-specific serialization, thread scheduling, or external API responses. Use explicit integer widths, checked arithmetic, canonical encodings, and deterministic ordering.

## Cryptography
Never implement cryptographic primitives from scratch. Use maintained libraries. Document algorithm, version, domain separation, encoding, and assumptions. Unit tests are not a crypto audit. Never put private keys or seed phrases in code, logs, Git, or AI prompts.

## Human approval required
Obtain explicit approval before changing consensus/finality, crypto algorithms or encodings, tokenomics/genesis, bridges, VM isolation/gas, state migrations/pruning, mainnet/release settings, validator keys, or treasury authority.

## Required checks
```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## End-of-task report
Report task, source inspected, files changed, behavior, exact test commands/results, security and compatibility risks, remaining limitations, Git status, and one next step.
