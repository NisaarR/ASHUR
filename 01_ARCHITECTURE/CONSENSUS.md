# ASHUR-BFT and Proof of Stake — proposed direction

**PROPOSED. Not a complete or implementable consensus specification yet.**

Intended direction: permissionless validator registration, staking/delegation, epoch-based validator sets, deterministic proposer rotation, BFT voting rounds, commit certificates, defined unbonding, and objectively provable slashing offenses.

A common BFT design target tolerates less than one-third Byzantine voting power under stated assumptions. That statement alone is not an implementation specification. Formalize the network model, quorum weights, validator snapshots, round changes, locks, timeouts, vote domains, certificates, upgrades, and safety/liveness behavior.

## Required before implementation
- Validator identity, key and stake model.
- Delegation, reward, withdrawal, unbonding and slashing.
- Epoch and validator-set transition.
- Proposer selection/randomness.
- Proposal validity, block limits and timestamps.
- Vote types, rounds, domains, quorum and certificate encoding.
- Lock/unlock and timeout/view-change rules.
- Equivocation evidence and penalties.
- Genesis/bootstrap and protocol upgrade.
- Safety halt, incident response and recovery.
- Safety/liveness analysis and adversarial simulation.

If conflicting valid commit certificates appear, follow a reviewed safety-halt procedure. Do not invent an automatic fork-choice rule. Performance targets require network simulation and reproducible benchmarks.

The M7 specification package draft is maintained in
`BFT_CONSENSUS_SPECIFICATION.md`. It describes a proposed Tendermint-like
two-phase direction only. No consensus, staking, slashing, validator-set, or
mainnet code is authorized until its implementation gates are approved.
