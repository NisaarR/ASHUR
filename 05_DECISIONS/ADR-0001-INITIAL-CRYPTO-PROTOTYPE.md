# ADR-0001: Initial transaction-authentication prototype

- **Status:** Accepted as prototype direction; not a finalized protocol standard.
- **Context:** An unsigned in-memory transaction model needed sender authentication before network admission.
- **Prototype:** Ed25519 via `ed25519-dalek` 2.x; SHA-256 via `sha2` 0.10; public-key-derived 32-byte addresses; transaction signing bytes include domain, version, chain ID, sender, recipient, amount, fee and nonce.
- **Benefit:** Signature binds the transaction fields and selected chain ID.
- **Limitations:** No canonical wire format, transaction ID, production key management, finalized network ID registry, or independent crypto audit.
- **Follow-up:** Specify byte-level vectors and address/string encoding before freezing compatibility.
