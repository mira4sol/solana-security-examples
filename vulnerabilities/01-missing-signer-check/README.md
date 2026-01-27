# Missing Signer Check

## Overview

A missing signer check vulnerability occurs when a program fails to verify that a required authority account has actually signed the transaction. This allows anyone to impersonate the authority and perform unauthorized actions.

## Severity

**Level**: Intermediate  
**Risk**: Critical

## The Vulnerability

### What Goes Wrong

When an instruction requires authorization (e.g., withdrawing funds), the program must verify that the authority account has signed the transaction. Without this check, an attacker can pass any public key as the "authority" without proving they control it.

### Attack Scenario

1. A vault stores funds with an `authority` pubkey that should control withdrawals
2. The vulnerable program accepts `authority` as an `AccountInfo` without checking `is_signer`
3. Attacker creates a transaction passing the real authority's pubkey but NOT signing with it
4. Program accepts the transaction and transfers funds to attacker
5. Attacker drains the vault without ever having the authority's private key

### Real-World Impact

- Complete loss of funds from any vault/account
- Unauthorized state changes
- Protocol takeover if admin keys aren't verified

## Code Comparison

### Vulnerable Code

| Anchor | Pinocchio |
|--------|-----------|
| `pub authority: AccountInfo<'info>` | `let [authority, ..] = accounts` |
| No `Signer` type | No `is_signer()` check |

### Secure Code

| Anchor | Pinocchio |
|--------|-----------|
| `pub authority: Signer<'info>` | `if !authority.is_signer() { return Err(...) }` |
| Type enforces signature | Explicit runtime check |

## Framework Comparison

### How Anchor Handles This

- **Built-in type**: `Signer<'info>` automatically requires signature
- **Compile-time safety**: Won't compile if you forget
- **Clear intent**: Code is self-documenting

```rust
#[derive(Accounts)]
pub struct SecureWithdraw<'info> {
    pub authority: Signer<'info>,  // Enforced!
}
```

### How Pinocchio Handles This

- **Manual check**: Must call `is_signer()` explicitly
- **Runtime validation**: Check happens during execution
- **Developer responsibility**: Easy to forget

```rust
if !authority.is_signer() {
    return Err(ProgramError::MissingRequiredSignature);
}
```

### Key Differences

| Aspect | Anchor | Pinocchio |
|--------|--------|-----------|
| Protection | Compile-time type | Runtime check |
| Lines of code | 1 (type annotation) | 3 (if statement) |
| Forgettability | Low (compiler catches) | High (no warning) |
| Performance | Same | Same |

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
✓ VULNERABLE: attacker withdraws without signing (proves exploit)
✗ SECURE: attacker rejected - MissingRequiredSignature (proves fix)
✓ BOTH: legitimate user can withdraw with signature
```

## Detection

### Manual Review

Look for:
- `AccountInfo` used for authority accounts (Anchor)
- Missing `is_signer()` checks (Pinocchio)
- Authority fields that should require signing

### Automated Tools

- Soteria: Detects missing signer checks
- Sec3 Radar: Flags unsigned authority patterns

## References

- [Sealevel Attacks - Signer Authorization](https://github.com/coral-xyz/sealevel-attacks/tree/main/programs/0-signer-authorization)
- [Solana Cookbook - Signers](https://solanacookbook.com/core-concepts/transactions.html#signers)
- [Anchor Book - Signer](https://www.anchor-lang.com/docs/the-accounts-struct#signer)

## Illustration

![Missing Signer Check](./assets/illustration.svg)
