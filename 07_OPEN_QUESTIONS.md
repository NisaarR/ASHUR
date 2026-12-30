# Open questions — an AI must not silently decide these

## Transactions/accounts
- Zero-value transfer behavior?
- Create absent recipient automatically?
- Fee burn/reward/treasury split?
- Self-transfer allowed and fee rule?
- Maximum transaction amounts/fees?
- Chain ID width and allocation registry?

## Consensus/economics
- Exact BFT protocol and safety/liveness assumptions?
- Voting power and validator-set transitions?
- Stake, rewards, slashing, unbonding parameters?
- Genesis supply, issuance and distribution?
- Governance, upgrade authority and timelocks?

## VM
- Native VM language/bytecode model?
- Deterministic gas model?
- EVM fork target?
- State/account mapping?

## Storage
- Authenticated state structure?
- Measurable retention guarantee?
- Archive challenge interval and repair window?
- Snapshot compatibility/migration policy?

## Network/product
- P2P transport and identity?
- Peer discovery/Sybil resistance?
- RPC methods/authentication/quotas?
- First interoperability target?
- Privacy priorities and threat model?
- AI permissions, budget and revocation model?
- Hardware/network profile for performance targets?
