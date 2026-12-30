# Sub-accounts (main-key signing)

**Status: PROPOSED. Not implemented.**
This is a **wallet feature**. It needs no new transaction type or consensus rule.

## 1. Goal
Use ASHUR in another wallet without the main private key ever leaving the main phone.

## 1A. In simple words
Think of a different membership card for each shop. The shop recognises you and keeps your
record, but two shops cannot match their cards to find that you are the same person.

| Item | Kept on | Job |
|---|---|---|
| Main key | Main phone only | Signs payments |
| dApp identity (one per dApp) | Main phone only | Proves the data is yours |
| Sub key (one per dApp) | Other device | Logs in |

Example: open a game on a laptop with a sub-account and approve once on the phone. The game
saves levels and items under your game identity. If the laptop is lost, remove the
sub-account, pair a new one and approve again: the same data returns.

## 2. Rules
1. Every transaction is signed by the **main key, on the main phone**.
2. The sub-account login can view selected assets, show the receive address and create
   payment requests. It cannot move any asset.
3. The sub-account has its own seed, unrelated to the main seed.
4. At most 2: 1 Permanent and 1 Temporary (expiry up to about 30 days, proposed).
5. Assets are chosen once, at creation. No asset can be added later. To change them,
   remove the sub-account and create a new one.
5A. Each sub-account can have only one pending request at a time.
6. No assets move. The address is the main address, so received funds land there.

## 3. Request flow
1. Main wallet pairs a sub key by QR code and records its public key.
2. Sub wallet creates a request (chain ID, asset, amount, recipient, fee, request ID,
   expiry) and signs it with the sub key.
3. Main wallet checks the sub key, asset, expiry and that the request ID is unused.
4. Main wallet shows the full details. The user approves or rejects.
5. On approval the main key signs a normal transaction and broadcasts it.

## 3A. dApp identity (data survives sub-account removal)
- App data is linked to a **dApp identity**, never to the sub key.
- The identity is a separate key per dApp, derived from the main seed and the dApp's
  domain (hardened derivation, method to be fixed). It never leaves the main phone.
- First login: the sub wallet asks, the user approves on the main phone, and the identity
  key signs a certificate: identity ID, sub public ID, dApp domain, issued time, expiry,
  counter.
- The dApp stores data under the identity ID and checks on each login that the sub key
  holds a valid certificate and signs the dApp's fresh challenge.
- Removing a sub-account keeps the identity and the data. A new sub-account gets a new
  certificate for the same identity.
- The dApp rejects certificates older than the highest counter it has seen. Certificates
  expire (proposed: 7 days), so a removed sub key stops working by then at the latest.
- Restoring the main seed recreates the same identities.
- The dApp must support this login. It learns the identity ID, not the main address.
- Tests: data survives remove and re-add; expired, older, wrong-dApp certificates and
  reused challenges are rejected.

Unlinkability: every dApp gets a different identity ID. The sub wallet also derives a
different session key per dApp from the sub seed; the "sub public ID" in a certificate is
that per-dApp key, so two dApps cannot match users by it. No global user or sub-account ID
is ever sent. This does not hide IP address, device fingerprint, shared email or phone, or
on-chain payments from the main address.

## 4. Risks
- A stolen sub seed cannot move funds. It can send fake requests, so the approval screen
  must show the full recipient and amount, and never approve automatically.
- Selected assets limit what the sub wallet displays. This is not privacy: the chain is
  public to anyone who knows the address.
- The main key is only as safe as the main phone and its seed backup.

## 5. Required tests
Unknown, removed or expired sub key; unlisted asset; second request while one is pending; third sub-account; reused request ID; wrong chain;
changed amount or recipient after signing: all rejected.

## 6. Later, only if needed
Automatic payments (AI agent, games) without approval need on-chain delegated keys with
limits. That is a separate protocol design.

The complete M11 sub-account specification draft is maintained in
`SUB_ACCOUNT_SPECIFICATION_DRAFT.md`. It adds pairing, request, certificate,
revocation, threat-model and acceptance-test boundaries without changing
consensus or introducing new transaction types.
