# ASHUR M11 Sub-Account Specification Draft

**Status: Maintainer-approved specification draft; implementation not authorized.**

Sub-accounts are a wallet feature. They add no transaction type, consensus rule,
chain account, or on-chain authority. The main key signs every payment.

## 1. Actors

| Actor | Key responsibility | Asset authority |
|---|---|---|
| Main wallet | Holds main seed and main signing key | Signs payments |
| Sub wallet | Holds independent sub seed and sub key | Cannot move assets |
| dApp | Stores app data under dApp identity | No main-key authority |
| Main user | Approves pairing, requests and removal | Final payment approval |

The sub seed must be unrelated to the main seed. No seed is transmitted.

## 2. Account model

The sub-account uses the same main on-chain address. No asset is transferred
to or owned by a sub key.

Assets are selected once at sub-account creation. To add or remove an asset,
the sub-account must be removed and recreated.

The maximum set is:

- one permanent sub-account;
- one temporary sub-account;
- no more than two active sub-accounts.

The temporary expiry duration is UNDECIDED. It must not exceed the approved
wallet policy.

## 3. Pairing

The main wallet records a sub public key only after explicit pairing.

Pairing must provide:

- sub public ID;
- sub-account type;
- selected asset namespace;
- chain/network ID;
- pairing ID;
- issued time;
- expiry;
- monotonic pairing counter;
- domain-separated main-wallet signature.

Pairing methods may use QR or local transport. Transport does not authorize
the pairing; the signed approval does.

## 4. Pending requests

One sub-account has at most one pending request.

A request includes:

- chain ID;
- asset;
- amount;
- recipient;
- fee;
- unique request ID;
- expiry;
- sub-account ID;
- sub signature.

The main wallet rejects:

- unknown or removed sub-account;
- expired request;
- duplicate request ID;
- unlisted asset;
- changed amount or recipient;
- wrong chain;
- invalid sub signature;
- second request while pending;
- third sub-account.

## 5. Approval flow

```text
sub wallet creates signed request
 -> main wallet verifies sub key and policy
 -> main wallet displays full recipient/amount/fee/chain
 -> user approves or rejects
 -> main key signs a normal ASHUR transaction
 -> transaction follows normal mempool/consensus/execution
 -> request is marked used/closed
```

The sub wallet cannot bypass the approval display or cause main-key signing.
Approval must be explicit and scoped to the exact signed request.

## 6. dApp identity

Each dApp receives a separate dApp identity key derived from the main seed and
dApp domain. The derivation method and hardened key format are UNDECIDED and
require a reviewed key-management specification.

A dApp certificate includes:

- identity ID;
- per-dApp sub public ID;
- dApp domain;
- issued time;
- expiry;
- monotonic counter;
- main-key or identity-key signature.

The dApp stores data under identity ID, never under the sub key or main address.

## 7. dApp login

```text
dApp sends fresh challenge
 -> sub wallet proves possession of sub key
 -> sub wallet presents valid dApp certificate
 -> dApp verifies identity, domain, expiry and counter
 -> sub key signs fresh challenge
 -> dApp accepts and opens identity data
```

The dApp must reject:

- expired certificate;
- certificate older than its highest accepted counter;
- wrong dApp domain;
- unknown sub public ID;
- reused challenge;
- invalid challenge signature;
- removed sub-account if it is still considered valid locally.

Certificate expiry must provide a bounded fallback even if revocation propagation
is delayed.

## 8. Remove and re-add

Removing a sub-account must:

- keep the dApp identity and its data;
- revoke or disqualify the old sub key;
- invalidate pending requests;
- preserve the main account address;
- permit a new sub key to receive a certificate for the same identity.

The remove operation must not revoke the main key or move assets.

## 9. Key separation and unlinkability

Every dApp gets:

- a different dApp identity;
- a separate derived sub/public session ID;
- no global sub-account ID.

The protocol may prevent dApp-to-dApp matching through the wallet's exposed
identity fields, but it does not hide:

- IP address;
- device fingerprint;
- shared account or email;
- public on-chain payments;
- dApp telemetry.

## 10. Threat model

Threats include:

- stolen sub seed;
- fake payment request;
- transaction rewriting after sub signing;
- recipient phishing;
- approval automation;
- reused request or challenge;
- stale pairing state;
- wrong dApp identity;
- counter rollback;
- compromised dApp;
- main-phone compromise;
- QR/transport substitution.

Controls include:

- sub key cannot sign chain transactions;
- exact approval display;
- independent request and transaction signatures;
- unique request/challenge IDs;
- monotonic counters;
- asset allowlist;
- expiry;
- main-key isolated signing;
- key-separated dApp identity;
- secure pairing confirmation.

## 11. Cryptographic boundaries

Cryptographic domains, seed derivation, signature formats, certificate encoding,
and byte vectors are UNDECIDED until a dedicated wallet cryptography review.

This draft does not authorize custom cryptography. Existing reviewed primitives
must be used through the project crypto boundary.

## 12. Required tests

Pairing:

- unknown sub key rejected;
- removed sub key rejected;
- expired pairing rejected;
- wrong chain rejected;
- reused pairing counter rejected;

Requests:

- unlisted asset rejected;
- second pending request rejected;
- reused request ID rejected;
- changed amount or recipient rejected;
- wrong fee or expiry rejected;
- main key only signs after explicit approval.

dApp login:

- remove and re-add preserves data;
- expired certificate rejected;
- older certificate rejected;
- wrong dApp certificate rejected;
- reused challenge rejected;
- missing identity signature rejected;

Security:

- stolen sub seed cannot move assets;
- sub seed differs from main seed;
- dApp cannot correlate users through sub public ID;
- no private key appears in logs or wire metadata;
- restoration recreates dApp identities.

## 13. Out of scope

- automatic payments without approval;
- on-chain delegated keys;
- AI agent budget enforcement;
- cross-device asset splitting;
- privacy of IP/device metadata;
- main seed export;
- new consensus transaction type;
- mainnet key ceremony.

