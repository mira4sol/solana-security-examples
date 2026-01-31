# Create Account DoS

## Overview

Programs create PDAs with `init` (or `create_account`). If an attacker pre-funds that PDA address with a small amount of lamports, `create_account` fails and the legitimate user cannot initialize. This causes denial of service (DoS).

## Severity

**Level**: Intermediate  
**Risk**: Medium

## The Vulnerability

### What Goes Wrong

The program uses `init` (or `create_account`) at a deterministic PDA. An attacker computes the same address and transfers 1 lamport (or rent-exempt minimum) to it. When the user calls `initialize`, `create_account` fails because the account already exists.

### Attack Scenario

1. Program creates user vault at `PDA(seeds = [b"vault", user])`.
2. Attacker derives the same PDA for a victim, funds it with 1 lamport.
3. Victim calls `initialize`; `create_account` fails.
4. Victim cannot use the program (DoS).

### Mitigation

- **Secure PDA:** Use a different seed (e.g. `vault_secure`) so user can init even if vulnerable PDA is squatted.
- **Handle pre-funded:** When `lamports > 0` and owner is system, use `allocate` + `assign` instead of `create_account`, then write state. Never overwrite existing initialized accounts.

## Code Comparison

### Vulnerable

| Anchor | Pinocchio |
|--------|-----------|
| `#[account(init, seeds = [...], ...)]` | Manual create; no pre-fund handling |
| Pre-funded PDA -> create fails | Same |

### Secure

| Anchor | Pinocchio |
|--------|-----------|
| Different seeds or allocate+assign when pre-funded | Check pre-funded; allocate+assign or different PDA |

## Running the Tests

```bash
# Anchor
cd anchor && anchor test

# Pinocchio
cd pinocchio && cargo test
```

## Illustration

![Create Account DoS](./assets/illustration.svg)
