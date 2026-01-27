# Account Reinitialization

## Overview

Account reinitialization vulnerabilities occur when a program allows an already-initialized account to be initialized again, potentially overwriting existing data or changing ownership.

## Severity

**Level**: Advanced  
**Risk**: Critical

## The Vulnerability

### What Goes Wrong

If a program doesn't check whether an account has already been initialized, an attacker can call the initialize instruction again to reset the account state, potentially changing the authority or other critical fields.

### Attack Scenario

1. Legitimate user initializes vault with their authority
2. Attacker calls initialize again on the same vault
3. Program doesn't check if already initialized
4. Attacker becomes the new authority
5. Attacker drains original user's funds

## Code Comparison

| Anchor | Pinocchio |
|--------|-----------|
| `init` constraint prevents reinit | Must check discriminator/flag manually |
| `init_if_needed` can be dangerous | Check `data_is_empty()` or use flag |

## Running the Tests

```bash
cd anchor && anchor test
cd pinocchio && cargo test
```

## Illustration

![Account Reinitialization](./assets/illustration.svg)
