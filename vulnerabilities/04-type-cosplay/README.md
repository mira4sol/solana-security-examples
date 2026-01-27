# Type Cosplay

## Overview

Type cosplay occurs when an attacker passes an account of the wrong type that shares a similar data layout. Without proper type discrimination, the program misinterprets the account data.

## Severity

**Level**: Advanced  
**Risk**: Critical

## The Vulnerability

### What Goes Wrong

If two account types share similar data layouts at certain offsets, an attacker can pass one type where another is expected. Without a discriminator check, the program accepts the wrong account type.

### Attack Scenario

1. Program has `Vault` and `User` account types
2. Both have a `balance` field at the same offset
3. Attacker creates a `User` account with high balance
4. Program accepts it as a `Vault` and allows withdrawal

## Code Comparison

| Anchor | Pinocchio |
|--------|-----------|
| `Account<'info, Vault>` auto-checks discriminator | Must manually verify discriminator bytes |

## Running the Tests

```bash
cd anchor && anchor test
cd pinocchio && cargo test
```

## Illustration

![Type Cosplay](./assets/illustration.svg)
