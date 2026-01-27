# Duplicate Mutable Accounts

## Overview

Duplicate mutable account vulnerabilities occur when the same account is passed multiple times to an instruction where it's treated as different accounts. This can lead to double-spending or state corruption.

## Severity

**Level**: Advanced  
**Risk**: High

## The Vulnerability

### What Goes Wrong

If an instruction accepts two mutable account parameters and doesn't verify they're different, an attacker can pass the same account twice. Operations that should affect different accounts end up affecting the same one twice.

### Attack Scenario

1. Instruction transfers from `source` to `destination`
2. Attacker passes same account for both
3. Deduct from source (account A), add to destination (also account A)
4. Net effect: balance increases instead of staying same!

## Code Comparison

| Anchor | Pinocchio |
|--------|-----------|
| `constraint = source.key() != destination.key()` | `if source.key() == destination.key() { return Err(...) }` |

## Running the Tests

```bash
cd anchor && anchor test
cd pinocchio && cargo test
```

## Illustration

![Duplicate Mutable Accounts](./assets/illustration.svg)
