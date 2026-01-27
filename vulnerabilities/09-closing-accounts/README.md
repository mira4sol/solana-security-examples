# Closing Accounts

## Overview

Closing account vulnerabilities occur when accounts are closed improperly, leaving data behind or not transferring all lamports, potentially allowing account revival attacks.

## Severity

**Level**: Advanced  
**Risk**: High

## The Vulnerability

### What Goes Wrong

When closing an account, if the data isn't zeroed or lamports aren't fully transferred, an attacker can potentially revive the account by adding lamports before garbage collection.

### Attack Scenario

1. User closes their vault account
2. Program transfers lamports but doesn't zero data
3. Attacker quickly adds lamports to revive account
4. Account still has old data, attacker exploits it

## Code Comparison

| Anchor | Pinocchio |
|--------|-----------|
| `close = destination` constraint | Must manually zero data and transfer lamports |

## Running the Tests

```bash
cd anchor && anchor test
cd pinocchio && cargo test
```

## Illustration

![Closing Accounts](./assets/illustration.svg)
