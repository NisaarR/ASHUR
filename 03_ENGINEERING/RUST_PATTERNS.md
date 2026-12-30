# Rust engineering patterns

- Follow workspace toolchain and edition; prefer safe Rust.
- Every `unsafe` block requires a written safety justification and review.
- Use explicit error enums and checked arithmetic for balance, fee, nonce, stake and gas.
- Avoid panics on untrusted input; `unwrap()` is generally for tests only.
- Keep functions focused, protocol types explicit, and APIs documented.
- Avoid unnecessary dependencies/features; review license, maintenance, advisories, MSRV and transitive dependencies.
- Keep `Cargo.lock` committed for this workspace.

## State transition pattern
```rust
pub fn apply(input: &Transaction, state: &mut State) -> Result<Receipt, Error> {
    validate_encoding(input)?;
    verify_authorization(input)?;
    let plan = calculate_transition(input, state)?; // no mutation
    state.commit(plan); // commit only after all fallible checks
    Ok(/* deterministic receipt */)
}
```
This is a pattern, not drop-in implementation. Ensure commit cannot partially fail.

Keep authentication/encoding errors distinct from state and storage errors. A sorted collection does not by itself define canonical serialization.
