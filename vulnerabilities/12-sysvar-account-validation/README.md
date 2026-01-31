# Sysvar Account Validation

## Overview

Sysvar account validation vulnerabilities occur when a program uses system accounts (sysvars) such as Clock or Instructions without verifying that the passed account is the real sysvar. Attackers can supply fake accounts with manipulated data, leading to signature bypasses or other critical failures.

## Severity

**Level**: Advanced  
**Risk**: Critical

## The Vulnerability

### What Goes Wrong

Programs trust sysvar accounts (Clock, Rent, Instructions, etc.) for cluster data. If the program does not verify the account address matches the canonical sysvar ID, an attacker can pass a fake account with arbitrary data. The program then uses that data as if it were authentic.

### Attack Scenario

1. Program expects the Clock sysvar to read the current slot.
2. Attacker creates a fake account with the same data layout and a chosen slot value.
3. Program uses the account without checking it is the real Clock sysvar.
4. Program records or acts on the fake slot (e.g. time checks, randomness).

### Real-World Impact

**Wormhole Bridge (February 2022, ~$325M):** The bridge used `load_instruction_at()` without verifying the Instructions sysvar account. An attacker provided a fake Instructions sysvar with fabricated verification data. The bridge assumed signatures were verified when they were not, leading to minting of 120,000 ETH on Solana and bridge abuse.

## Code Comparison

### Vulnerable Code

| Anchor | Pinocchio |
|--------|-----------|
| `pub clock: AccountInfo<'info>` | Use clock account without address check |
| No `address` constraint | No `clock.address() == CLOCK_SYSVAR_ID` check |

### Secure Code

| Anchor | Pinocchio |
|--------|-----------|
| `#[account(address = sysvar::clock::ID)]` or `Sysvar<Clock>` | `if clock.address().as_ref() != CLOCK_SYSVAR_ID { return Err(...) }` |
| Compile-time / constraint enforcement | Explicit runtime check |

## Framework Comparison

### How Anchor Handles This

Use the `address` constraint to bind the account to the canonical sysvar:

```rust
#[account(address = anchor_lang::solana_program::sysvar::clock::ID)]
pub clock: AccountInfo<'info>,
```

Alternatively, use `Clock::get()` (which reads the real sysvar) or `Sysvar<Clock>` when passing the Clock account.

### How Pinocchio Handles This

Manually verify the account key before use:

```rust
if clock.address().as_ref() != CLOCK_SYSVAR_ID.as_slice() {
    return Err(ProgramError::Custom(ERROR_INVALID_SYSVAR));
}
```

## Running the Tests

```bash
# Anchor
cd anchor && anchor test

# Pinocchio
cd pinocchio && cargo test
```

## Test Output

### Exploit Demonstration

```
✓ VULNERABLE: wrong account accepted as clock, fake slot recorded (proves exploit)
✗ SECURE: wrong account rejected - invalid sysvar (proves fix)
✓ SECURE: real Clock sysvar accepted, correct slot recorded
```

## Detection

### Manual Review

- Look for use of Clock, Rent, or Instructions sysvars via raw `AccountInfo` without an `address` constraint (Anchor).
- Look for missing `account.key() == sysvar::*::ID` or equivalent checks (Pinocchio / native).

### Automated Tools

- Soteria and similar scanners can flag unverified sysvar usage.

## References

- [Wormhole Post-Mortem](https://blog.neodyme.io/posts/wormhole/)
- [Solana Sysvars](https://docs.solana.com/developing/runtime-facilities/sysvars)
- [Sealevel / sysvar validation](https://github.com/coral-xyz/sealevel-attacks)

## Illustration

![Sysvar Account Validation](./assets/illustration.svg)
