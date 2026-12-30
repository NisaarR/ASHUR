# Transaction and cryptographic format

**Ed25519 prototype exists; final encoding is not frozen.**

Current prototype direction: `ed25519-dalek` 2.x; SHA-256 public-key/address derivation; domain prefixes; transaction version and chain ID in signed bytes; sender, recipient, amount, fee, nonce included; strict signature verification and sender/public-key binding. Recent code uses big-endian integer fields in manually assembled signing bytes.

Required next work:
1. Canonical wire encoder/decoder and exact byte layout.
2. Chain/network ID type and registry.
3. Transaction version and compatibility policy.
4. Signature encoding and rejection rules.
5. Transaction ID hash and domain.
6. Decide whether transaction ID includes signature/public key.
7. Duplicate/replay behavior.
8. Fee accounting/distribution/burn rules.
9. Zero, self-transfer, missing-recipient semantics.
10. Size and resource limits.
11. Byte-level test vectors.
12. Production key generation, encryption, backup and recovery.

Deterministic test seeds are test-only. Production keys need a secure random source and reviewed wallet/key-management design. Never serialize a Rust struct's memory layout or hash Debug/unspecified JSON output.
