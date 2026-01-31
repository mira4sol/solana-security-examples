# Account Reload After CPI

## Overview

After a cross-program invocation (CPI), account data can change. If the program checks balances or other state using the in-memory copy **without reloading**, it operates on stale data. Attackers can structure flows (e.g. multiple transfers in one transaction) so that stale checks pass when they should not.

## Severity

**Level**: Advanced  
**Risk**: High

## The Vulnerability

### What Goes Wrong

The program performs a token transfer via CPI, then enforces a rule like "source balance ≥ MIN". Without reloading the token account, it uses the **pre-CPI** balance. The actual balance may be lower; the check can incorrectly pass.

### Attack Scenario

1. User has 100 tokens. Program transfers 95 via CPI, then requires balance ≥ 10.
2. Without reload: program still sees 100, check passes.
3. With reload: program sees 5, check fails as intended.

### Real-World Impact

Found in audits. Can enable double-spend, bypass minimum-balance rules, or similar logic bugs when combined with balance checks.

## Code Comparison

### Vulnerable

| Anchor | Pinocchio |
|--------|-----------|
| CPI `token::transfer` then `require!(from.amount >= MIN)` | Use balance from account without re-read after CPI |
| No `reload()` | No re-borrow / re-deserialize |

### Secure

| Anchor | Pinocchio |
|--------|-----------|
| `ctx.accounts.from.reload()?` then `require!(from.amount >= MIN)` | Re-read account data after CPI, then check |
| Fresh balance used | Fresh balance used |

## Running the Tests

```bash
# Anchor
cd anchor && anchor test

# Pinocchio
cd pinocchio && cargo test
```

## Illustration

![Account Reload After CPI](./assets/illustration.svg)
