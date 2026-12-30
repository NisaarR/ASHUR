# ASHUR M11 AAIP Specification Draft

**Status: Maintainer-approved specification draft; implementation not authorized.**

AAIP defines AI-agent identity, scoped authorization, task receipts, and revocation.
It does not make AI output correctness automatically verifiable.

## 1. Identity model

An agent has:

- a separate protocol identity key;
- optional human owner identity;
- scoped permissions;
- a nonce or counter;
- issued and expiry times;
- revocation state;
- task and spending limits.

An agent identity must not equal an owner account or sub-account key.

## 2. Permission principles

Default permissions are deny-by-all.

A permission grant must specify:

- owner identity;
- agent identity;
- permitted account or asset namespace;
- maximum amount and currency;
- per-task and total budget;
- recipient allowlist or explicit recipient policy;
- permitted action types;
- start and expiry time;
- nonce/counter;
- revocation key or authority.

Unlimited authority, hidden recipients, and automatically renewable budgets are
not approved.

## 3. Grant lifecycle

```text
owner creates scoped grant
 -> explicit human approval
 -> agent receives grant credential
 -> agent creates task request
 -> task request is bounded and countered
 -> owner or reviewed automation approves/ rejects
 -> signed normal chain transaction executes
 -> receipt closes task state
```

Every approval must identify the exact asset, amount, recipient, expiry, and
action. An agent may prepare requests but must not move assets outside grant
scope.

## 4. Task receipts

A task receipt contains:

- task ID;
- agent identity;
- owner identity;
- input commitment;
- action commitment;
- environment/version commitment;
- acceptance condition commitment;
- result commitment;
- start/expiry time;
- fee or payment commitment;
- success/failure status;
- counter/nonce.

A receipt proves the declared assertion was signed or recorded. It does not prove
that an AI answer is semantically correct.

## 5. Escrow

Escrow is optional and requires:

- payer;
- payee;
- amount;
- acceptance condition;
- dispute window;
- challenge authority;
- timeout/refund rule;
- fee handling;
- replay protection.

Any discretionary dispute authority requires separate governance and custody
review.

## 6. Revocation

An owner must be able to revoke:

- all agent authority;
- one permission category;
- one recipient;
- one asset;
- one task;
- one temporary grant.

Revocation must include monotonic counter and take effect according to a
separately specified propagation and expiry policy.

An old but cryptographically valid grant must not remain usable after the
owner's highest accepted revocation counter.

## 7. Replay and counter rules

All grants, tasks, and certificates use:

- chain ID;
- agent/owner identity;
- unique grant/task ID;
- monotonic counters;
- explicit expiry;
- canonical encoding;
- domain-separated signatures.

Expired, out-of-order, reused, wrong-chain, changed-recipient, changed-budget,
and changed-action records are rejected.

## 8. Threat model

Threats include:

- stolen agent key;
- malicious owner or agent software;
- prompt or tool injection;
- transaction rewriting;
- approval fatigue;
- replayed task receipt;
- stale revocation;
- compromised dApp;
- sybil agent identity;
- escrow dispute capture;
- billing or budget overflow;
- receipt forgery;
- metadata privacy leakage.

Controls include:

- explicit approval screen;
- hardware or isolated key storage;
- signed canonical requests;
- bounded budgets;
- recipient allowlists;
- counter/revocation checks;
- atomic spending state;
- challenge/dispute rates;
- independent receipt verification;
- least data on-chain.

## 9. Human approval

Human approval is required for:

- grant creation;
- grant expansion;
- recipient change;
- budget increase;
- expiry extension;
- removing revocation;
- discretionary escrow release.

Routine task execution may proceed only inside a previously approved grant.

## 10. Required tests

- stolen agent key cannot exceed grant;
- unknown/expired/revoked grant rejected;
- recipient outside allowlist rejected;
- budget overflow rejected;
- one pending task per grant if required;
- reused task ID rejected;
- stale revocation counter rejected;
- wrong chain/owner/agent rejected;
- changed amount or recipient rejected;
- escrow timeout refunds correctly;
- no partial spend on failure;
- revocation prevents new signatures;
- dApp learns no owner identity;
- replay and receipt forgery rejected.

## 11. Out of scope

- autonomous unlimited payments;
- semantic AI correctness proof;
- reputation or labor-market economics;
- dispute governance;
- cross-chain task authority;
- agent identity and LLM training linkage;
- production key storage;
- on-chain model weights or personal data.

