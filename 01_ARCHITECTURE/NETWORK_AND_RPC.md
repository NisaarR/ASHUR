# P2P networking and RPC

**PROPOSED.** P2P requirements: version negotiation, authenticated peer identity, explicit framing and size limits, rate limits/backpressure, untrusted-message validation, duplicate/replay controls, bounded queues, peer abuse handling and metrics.

RPC direction: JSON-RPC and WebSocket. Public reads must not expose secrets. Writes pass normal validation/mempool paths. Admin methods must be separate, authenticated, and disabled publicly by default. No public signing-key access or arbitrary command execution.

Exact methods, schemas, error codes, authentication, quotas, transports and compatibility are UNDECIDED.

The M6 P2P/mempool design draft is maintained in
`P2P_MEMPOOL_PROTOCOL.md`. TCP and Ed25519 identity are approved directions
only; framing values, handshake domains, discovery, and rate limits remain
separate decisions.

The M9 RPC and wallet draft is maintained in
`RPC_WALLET_SPECIFICATION_DRAFT.md`. JSON-RPC and WebSocket are approved
directions only. No public signing, admin bypass, wallet key storage, or
production key API is implemented or authorized.
