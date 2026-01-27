# Missing Owner Check

## Overview

A missing owner check vulnerability occurs when a program fails to verify that an account is owned by the expected program. This allows attackers to pass fake accounts owned by different programs, potentially with malicious data.

## Severity

**Level**: Intermediate  
**Risk**: Critical

## The Vulnerability

### What Goes Wrong

Every Solana account has an `owner` field indicating which program can modify it. When a program accepts an account without verifying its owner, an attacker can create a fake account with the same data layout but owned by a different program (like System Program), allowing them to control the data.

### Attack Scenario

1. Program expects a "Vault" account owned by itself
2. Attacker creates a System Program-owned account with same data layout
3. Attacker sets the "authority" field to their own pubkey
4. Program accepts the fake account without checking owner
5. Attacker withdraws funds because they "own" the fake vault

### Real-World Impact

- Theft of funds from any vault
- Unauthorized state manipulation
- Complete protocol compromise

## Code Comparison

### Vulnerable Code

| Anchor | Pinocchio |
|--------|-----------|
| `/// CHECK: no owner verification` | `// No owner() check` |
| `pub vault: AccountInfo<'info>` | `let data = vault.try_borrow_data()?;` |

### Secure Code

| Anchor | Pinocchio |
|--------|-----------|
| `pub vault: Account<'info, Vault>` | `if vault.owner() != program_id { return Err(...) }` |
| Type enforces ownership | Explicit runtime check |

## Framework Comparison

### How Anchor Handles This

- **Account<'info, T>** type automatically verifies owner
- Compile-time enforcement via type system
- Also verifies discriminator and data structure

```rust
#[derive(Accounts)]
pub struct SecureWithdraw<'info> {
    // Account<> type verifies owner == program_id
    pub vault: Account<'info, Vault>,
}
```

### How Pinocchio Handles This

- Must manually check `account.owner()`
- Compare against expected program ID
- Runtime check required

```rust
if vault.owner() != program_id {
    return Err(ProgramError::IllegalOwner);
}
```

### Key Differences

| Aspect | Anchor | Pinocchio |
|--------|--------|-----------|
| Protection | Type-based | Manual check |
| Lines of code | 0 (built into type) | 3 (if statement) |
| Forgettability | Low | High |
| Additional checks | Discriminator, deserialization | Manual |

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
✓ VULNERABLE: attacker uses fake account owned by System Program (proves exploit)
✗ SECURE: fake account rejected - IllegalOwner (proves fix)
✓ BOTH: legitimate program-owned account works correctly
```

## Detection

### Manual Review

Look for:
- `AccountInfo` used instead of `Account<T>` (Anchor)
- Missing `account.owner()` checks (Pinocchio)
- Accounts that should only be modified by your program

### Automated Tools

- Soteria: Detects missing owner checks
- Sec3 Radar: Flags unverified account ownership

## References

- [Sealevel Attacks - Owner Checks](https://github.com/coral-xyz/sealevel-attacks/tree/main/programs/2-owner-checks)
- [Solana Account Model](https://solana.com/docs/core/accounts)
- [Anchor Book - Account Types](https://www.anchor-lang.com/docs/account-types)

## Illustration

![Missing Owner Check](./assets/illustration.svg)
