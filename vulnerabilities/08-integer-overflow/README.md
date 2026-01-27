# Integer Overflow

## Overview

Integer overflow vulnerabilities occur when arithmetic operations exceed the maximum value a data type can hold, causing the value to wrap around. In financial applications, this can lead to massive unintended values.

## Severity

**Level**: Intermediate  
**Risk**: High

## The Vulnerability

### What Goes Wrong

Using unchecked arithmetic operations like `+`, `-`, `*` can cause values to wrap around when they exceed `u64::MAX` or go below 0, potentially allowing attackers to create tokens from nothing or drain accounts.

### Attack Scenario

1. User has balance of 10 tokens
2. Attacker triggers withdrawal of 11 tokens
3. Without checked arithmetic: `10 - 11` wraps to `u64::MAX - 1`
4. Attacker now has near-infinite balance

## Code Comparison

| Anchor | Pinocchio |
|--------|-----------|
| `checked_add()`, `checked_sub()` | Same - use checked methods |
| `require!()` for bounds | Manual bounds checking |

## Running the Tests

```bash
cd anchor && anchor test
cd pinocchio && cargo test
```

## Illustration

![Integer Overflow](./assets/illustration.svg)
