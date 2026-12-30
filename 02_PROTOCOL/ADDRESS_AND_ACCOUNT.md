# Address and account model

**Partly implemented prototype; final address format UNDECIDED.**

Current prototype: `Address` is 32 bytes; public-key-derived address uses SHA-256 with a domain prefix. Account stores `u128` balance and `u64` nonce.

Proposed human-readable formats: native `ash1...` Bech32m; testnet `tash1...`; devnet `dash1...`; EVM accounts use `0x` address representation. These are proposals only. Current Rust `Address` is not a Bech32m string.

Open decisions: exact HRPs/network mapping, payload version, smart/multisig accounts, key rotation/recovery, creation semantics, contract derivation, and native/EVM identity linking. Never assume native and EVM address types are interchangeable.
