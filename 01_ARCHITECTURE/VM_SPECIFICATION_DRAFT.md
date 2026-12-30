# ASHUR M8 Virtual Machine Specification Draft

**Status: Maintainer-approved specification draft; implementation not authorized.**

This document defines review boundaries for a native ASHUR VM and a pinned
EVM environment. It does not choose bytecode, gas prices, fork, state mapping,
precompiles, or cross-VM atomicity.

## 1. Execution principle

Every VM environment must satisfy:

- deterministic execution for the same parent state and inputs;
- bounded resource use;
- explicit rollback on failure;
- no host clock, filesystem, random source, or network access;
- capability-limited host calls;
- versioned configuration and bytecode;
- reproducible conformance vectors;
- no implicit cross-VM calls.

VM output cannot include nondeterministic values or thread scheduling.

## 2. Native ASHUR VM

### 2.1 Required specification

The native VM specification must define:

- bytecode format and magic;
- instruction set and exact opcode semantics;
- integer widths and overflow behavior;
- stack depth and stack item representation;
- linear memory model and bounds;
- control-flow rules;
- call-frame, recursion, and return rules;
- gas accounting and gas-price schedule;
- host interface and capability IDs;
- contract address derivation;
- account and storage mapping;
- receipt, event, and return-data format;
- failure and rollback semantics.

No native VM source is authorized until these fields have been reviewed.

### 2.2 Determinism

The native VM must reject:

- unknown opcodes;
- non-canonical bytecode;
- unaligned or out-of-bounds memory access;
- integer overflow/underflow unless explicitly approved;
- invalid control flow;
- recursion beyond a fixed limit;
- host calls outside the capability allowlist;
- resource limit exceedance.

Native VM execution must not observe process-local environment variables,
wall-clock time, OS randomness, filesystem contents, network responses, or
floating-point nondeterminism.

### 2.3 Host interface

Host calls are capability-based. A call must declare:

- capability ID;
- input commitment;
- gas cost;
- state-read or state-write permission;
- deterministic failure code;
- maximum output size;
- rollback behavior.

External AI, oracle, archive, and RPC services are explicit inputs. Their
network responses cannot directly determine execution.

### 2.4 Resource model

The final resource model must specify:

- base transaction gas;
- opcode gas table;
- memory expansion cost;
- call depth cost;
- call-data and return-data limits;
- code-size limits;
- storage operation cost;
- block and transaction maximum gas;
- fee charging and out-of-gas behavior.

No numerical gas values are approved.

## 3. EVM integration

### 3.1 Candidate implementation

The candidate is `revm`. Adoption requires dependency review of:

- maintained version;
- license;
- Rust toolchain/MSRV;
- transitive dependencies;
- security advisories;
- reproducible build behavior;
- conformance test coverage;
- upstream release/upgrade policy.

Pinning is mandatory. A Cargo range or floating major version is insufficient.

### 3.2 Pinned configuration

The integration specification must define:

- exact revm version and commit;
- EVM fork schedule;
- chain configuration;
- precompiles;
- gas schedule;
- opcode behavior;
- account and storage mapping;
- address derivation;
- transaction mapping;
- receipt/log mapping;
- return-data commitment;
- state-root integration;
- upgrade activation rule.

No fork or precompile set is approved.

### 3.3 Isolation

The EVM environment must be isolated by process or reviewed runtime boundary.
It must receive:

- an explicit canonical state snapshot;
- canonical block context;
- bounded gas;
- bounded code/data input;
- bounded output.

It must not:

- access process environment;
- open files or sockets;
- spawn subprocesses;
- access host randomness;
- perform uncontrolled native calls;
- mutate shared state outside the host transaction plan.

## 4. Native and EVM state mapping

Native and EVM identities must not be assumed interchangeable.

The specification must define:

- native account ID;
- EVM address;
- identity-link policy;
- storage namespace;
- contract namespace;
- collision prevention;
- receipt namespace;
- replay protection.

No linking rule is approved.

## 5. Cross-VM calls

Cross-VM calls are not implicit in v1.0.

Any later protocol must specify:

- call identifier and nonce;
- atomicity;
- fee and gas split;
- receipt type;
- success/failure propagation;
- rollback;
- timeout;
- replay prevention;
- bounded call depth;
- failure-domain separation.

No cross-VM call is authorized by this draft.

## 6. Failure semantics

VM failure must:

- consume or refund gas under a separately approved policy;
- leave no partial state mutation;
- emit a deterministic receipt;
- return a bounded reason/error commitment;
- preserve parent state;
- halt or isolate the execution environment as required.

Panic from untrusted contract input is prohibited.

## 7. Conformance

Required conformance vectors:

- opcode semantics;
- integer edge cases;
- stack/memory boundaries;
- control-flow boundaries;
- host-call capabilities;
- gas edge cases;
- out-of-gas behavior;
- state rollback;
- EVM/revm differential replay;
- cross-architecture replay;
- malformed bytecode.

Differential testing must include hardware and compiler disclosure.

## 8. Security review gates

Implementation requires:

- threat model;
- dependency audit;
- VM isolation review;
- gas and resource analysis;
- fuzz testing;
- independent VM review;
- adversarial testnet;
- reproducible conformance vectors;
- approved activation and rollback procedures.

No production VM claim is authorized without these gates.

