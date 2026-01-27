# Insecure Randomness

## Overview

Insecure randomness vulnerabilities occur when programs use predictable on-chain data (like slot, timestamp, or block hash) as a source of randomness. Attackers can predict or manipulate these values.

## Severity

**Level**: Advanced  
**Risk**: Medium

## The Vulnerability

### What Goes Wrong

On-chain randomness is extremely difficult to achieve securely. Using predictable data like slot numbers, timestamps, or block hashes allows attackers to predict outcomes or front-run transactions.

### Attack Scenario

1. Game uses slot number for randomness
2. Attacker sees current slot, predicts next
3. Attacker only submits when outcome is favorable
4. Attacker always wins

## Code Comparison

| Anchor | Pinocchio |
|--------|-----------|
| Use VRF oracles (Switchboard, Chainlink) | Same - external VRF required |
| `Clock::get()?.slot` is predictable! | `clock.slot` is predictable! |

## Secure Alternatives

- Switchboard VRF
- Chainlink VRF
- Commit-reveal schemes
- Orao Network

## Running the Tests

```bash
cd anchor && anchor test
cd pinocchio && cargo test
```

## Illustration

![Insecure Randomness](./assets/illustration.svg)
