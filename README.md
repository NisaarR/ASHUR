# ASHUR Project Bible

Central AI-readable knowledge base for ASHUR: project vision, system specifications, protocol proposals, engineering patterns, security boundaries, roadmap, decision records, and technical diagrams.

## Read first
1. `AGENTS.md` — rules for Copilot and coding agents.
2. `00_FOUNDATION/PROJECT_VISION.md` — what ASHUR is intended to become.
3. `00_FOUNDATION/STATUS_REGISTER.md` — implemented vs proposed vs undecided.
4. `01_ARCHITECTURE/SYSTEM_OVERVIEW.md` — node architecture.
5. `03_ENGINEERING/SECURITY_MODEL.md` — security boundaries.
6. `04_ROADMAP/MILESTONES.md` — incremental build order.
7. `COPILOT_FIRST_PROMPT.md` — first Copilot instruction.

## Status labels
- **IMPLEMENTED (prototype):** exists in source, but is not automatically production-ready.
- **PROPOSED:** design direction; needs a detailed specification and review.
- **TARGET:** aspirational, must be measured.
- **UNDECIDED:** an AI must not invent this decision.
- **DEFERRED:** postponed until prerequisites are met.

A proposal or diagram is not a finalized protocol rule. Protocol-visible decisions must be captured in an accepted ADR, implemented, tested, and documented.

## Diagrams
`diagrams/` contains SVG images and their editable Mermaid source. Text specifications and accepted ADRs take precedence over diagrams.

## Current status snapshot
The current Rust workspace contains an early `ashur-primitives` crate with in-memory account/state transitions and a prototype Ed25519 signed-transaction flow, SHA-256-based public-key address derivation, and chain-ID-bound signing bytes. The user reported 8 tests passing and Clippy passing for that revision. Re-check the actual repository before relying on this snapshot.

This is not a complete or production-ready blockchain. Canonical wire encoding, transaction IDs, state roots, persistent storage, blocks, networking, consensus, VMs, production wallet/key management, testnet operations, and audits remain incomplete.

Review notes from the current prototype: duplicate account creation can overwrite an existing account; self-transfer balance checking was too restrictive; fee destination/accounting is not defined. Verify whether these issues remain before changing code.
