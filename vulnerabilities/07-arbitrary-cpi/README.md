# Arbitrary CPI

## Overview

Arbitrary CPI vulnerabilities occur when a program performs Cross-Program Invocations (CPI) to user-supplied program addresses without verification, allowing attackers to redirect calls to malicious programs.

## Severity

**Level**: Advanced  
**Risk**: Critical

## The Vulnerability

### What Goes Wrong

If a program accepts a program ID from user input for CPI without verifying it matches the expected program, attackers can substitute malicious programs that mimic expected interfaces but perform different actions.

### Attack Scenario

1. Program expects to call Token Program for transfers
2. Attacker passes their malicious program ID instead
3. Program doesn't verify the target program
4. Malicious program is invoked, potentially stealing funds

## Code Comparison

| Anchor | Pinocchio |
|--------|-----------|
| `Program<'info, Token>` validates program ID | Must manually verify `program.key() == expected_id` |

## Running the Tests

```bash
cd anchor && anchor test
cd pinocchio && cargo test
```

## Illustration

![Arbitrary CPI](./assets/illustration.svg)
