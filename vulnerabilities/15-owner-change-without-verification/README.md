# Owner Change Without Verification

## Overview

A program performs CPI with a mutable account. If it does not verify that the account's owner is unchanged after the CPI, a malicious callee could reassign ownership. The program continues under the assumption the account is still owned by the expected program, leading to bypasses or misuse.

## Severity

**Level**: Advanced  
**Risk**: Medium

## The Vulnerability

### What Goes Wrong

The program checks `account.owner == expected` at entry, invokes another program via CPI (passing that account), then continues using it. It does not re-check owner after CPI. A malicious CPI target could change the account's owner; the program still trusts it.

### Attack Scenario

1. Program checks owner at start, then CPIs to a user-supplied or composable program.
2. Malicious program changes the account's owner during CPI.
3. Program continues using the account assuming original owner.
4. Later logic (e.g. permissions) is bypassed.

### Mitigation

Store `owner_before = account.owner` before CPI. After CPI, `require!(account.owner == owner_before)` (or equivalent). Reject if owner changed.

## Code Comparison

### Vulnerable

| Anchor | Pinocchio |
|--------|-----------|
| CPI with mutable account, no owner check | Same |

### Secure

| Anchor | Pinocchio |
|--------|-----------|
| `let owner_before = *account.owner`; CPI; `require!(account.owner == owner_before)` | Store owner, CPI, verify unchanged |

## Running the Tests

```bash
# Anchor
cd anchor && anchor test

# Pinocchio
cd pinocchio && cargo test
```

## Illustration

![Owner Change Without Verification](./assets/illustration.svg)
