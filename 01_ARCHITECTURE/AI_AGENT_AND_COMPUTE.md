# AI-agent and verifiable-compute concepts

These are ecosystem proposals, not current chain functionality.

## AAIP — ASHUR AI Agent Protocol
Possible features: agent identity/key rotation; human-issued scoped spending permissions; per-task/time budgets; agent-to-agent payments; escrow; acceptance conditions; completion receipts; reputation/disputes; immediate human revocation and recovery. An agent must never receive unlimited authority by default.

## AVCP — ASHUR Verifiable Compute Protocol
Possible features: provider identity; job/input commitments; environment identity; output commitment; reproducibility or proofs where practical; acceptance criteria; challenges/disputes; payment release. Hashing an AI answer does not prove it is correct.

## Separate development autopilot
Proposed separate repository `ASHUR-AI-AUTOPILOT`, not a consensus dependency. Start with Project Director/Orchestrator, Rust Engineer, and independent QA Engineer; add specialists later. Workflow: approved spec → small task → isolated branch → implementation → tests → independent review → CI → docs → human approval. AI must not independently alter consensus, token supply, bridge verification, mainnet release, treasury or production keys.

The M11 AAIP protocol draft is maintained in `AAIP_SPECIFICATION_DRAFT.md`.
It defines least-privilege agent identity and revocation boundaries. Any
implementation requires separate scope, dispute, escrow, and key-management
approval.
