# Security model

## Assets
Consensus/finality; user balances and contract state; validator/user keys; authorization/replay protection; state roots, blocks and snapshots; bridge escrow/messages; VM isolation/resources; governance/treasury/upgrades.

## Threat actors
Malicious users, Sybil peers, DoS attackers, Byzantine/compromised validators, malicious proposers, transaction-order manipulators, compromised RPC/archive providers, malicious contracts, dependency/build-pipeline attackers, and misconfigured AI agents.

## Controls
Strict parsing and resource bounds; signatures/chain IDs/nonces; checked arithmetic and atomicity; deterministic execution/canonical encoding; formally specified BFT; least-privilege keys; reviewed/timelocked upgrades; reproducible builds; dependency review; fuzzing; adversarial testnets; independent audits.

## Key management
Never store production keys in source, Git, logs, ordinary config, or prompts. Use isolated key management, restricted access, backup/recovery, rotation and runbooks.

## Post-quantum readiness
Evaluate NIST ML-KEM (FIPS 203), ML-DSA (FIPS 204), and SLH-DSA (FIPS 205) for future crypto agility. This is research, not a decision to use PQ signatures on every transaction now.

## Mainnet gate
No mainnet readiness claim without threat model, adversarial testnets, independent audits, key ceremonies, incident response, recovery drills, monitoring and approved governance.
