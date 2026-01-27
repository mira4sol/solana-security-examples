# PDA Bump Seed Canonicalization

## Overview

PDA bump seed vulnerabilities occur when a program accepts any valid bump seed instead of requiring the canonical (highest) bump. Multiple bump values can generate valid PDAs from the same seeds, allowing attackers to create alternative PDAs.

## Severity

**Level**: Advanced  
**Risk**: High

## The Vulnerability

### What Goes Wrong

`find_program_address` returns the canonical bump (highest value that produces a valid PDA). If a program accepts user-provided bumps without verification, attackers can use non-canonical bumps to create different PDAs that the program incorrectly trusts.

### Attack Scenario

1. Program derives PDA with bump=255 (canonical)
2. Attacker finds bump=254 also produces valid PDA (different address!)
3. Attacker initializes their own account at the non-canonical PDA
4. Program accepts it because it doesn't verify canonical bump

## Code Comparison

| Anchor | Pinocchio |
|--------|-----------|
| `#[account(seeds=[...], bump)]` stores canonical | Must use `find_program_address` and store bump |
| `bump = vault.bump` verifies stored bump | Must compare bumps explicitly |

## Running the Tests

```bash
cd anchor && anchor test
cd pinocchio && cargo test
```

## Illustration

![PDA Bump Seed](./assets/illustration.svg)
