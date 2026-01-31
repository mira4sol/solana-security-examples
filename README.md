# Solana Security Examples

A comprehensive collection of security vulnerability examples for Solana programs, demonstrating both **Anchor** and **Pinocchio** implementations.

Each example includes:
- A **vulnerable** instruction with the security flaw
- A **secure** version with the fix applied
- **Clear inline comments** explaining the issue and the fix
- **Tests** that demonstrate the exploit and verify the fix
- **SVG illustrations** visualizing the attack flow

## Quick Start

### Prerequisites

- Rust 1.75+
- Solana CLI 1.18+
- Anchor CLI 0.30+
- Node.js 18+

### Build All Programs

```bash
# Build all Pinocchio programs
cargo build-sbf --workspace

# Build all Anchor programs
./scripts/build-all.sh
```

### Run All Tests

```bash
# Run all tests
./scripts/run-all-tests.sh

# Or individually:
# Pinocchio tests
cargo test --workspace

# Anchor tests (per vulnerability)
cd vulnerabilities/01-missing-signer-check/anchor && anchor test
```

## Vulnerability Index

| # | Vulnerability | Level | Description |
|---|--------------|-------|-------------|
| [01](./vulnerabilities/01-missing-signer-check/) | Missing Signer Check | Intermediate | Failing to verify transaction signatures |
| [02](./vulnerabilities/02-missing-owner-check/) | Missing Owner Check | Intermediate | Not validating account program ownership |
| [03](./vulnerabilities/03-account-data-matching/) | Account Data Matching | Intermediate | Accepting unvalidated account data |
| [04](./vulnerabilities/04-type-cosplay/) | Type Cosplay | Advanced | Incorrect account type interpretation |
| [05](./vulnerabilities/05-pda-bump-seed-canonicalization/) | PDA Bump Seed | Advanced | Non-canonical bump seeds allowing PDA spoofing |
| [06](./vulnerabilities/06-account-reinitialization/) | Account Reinitialization | Advanced | Re-initializing already initialized accounts |
| [07](./vulnerabilities/07-arbitrary-cpi/) | Arbitrary CPI | Advanced | Unchecked cross-program invocations |
| [08](./vulnerabilities/08-integer-overflow/) | Integer Overflow | Intermediate | Arithmetic operations without bounds checking |
| [09](./vulnerabilities/09-closing-accounts/) | Closing Accounts | Advanced | Improper account closure leaving lamports/data |
| [10](./vulnerabilities/10-duplicate-mutable-accounts/) | Duplicate Mutable Accounts | Advanced | Same account passed multiple times as mutable |
| [11](./vulnerabilities/11-insecure-randomness/) | Insecure Randomness | Advanced | Predictable on-chain randomness |
| [12](./vulnerabilities/12-sysvar-account-validation/) | Sysvar Account Validation | Advanced | Using Clock/Instructions sysvar without address check |
| [13](./vulnerabilities/13-account-reload-after-cpi/) | Account Reload After CPI | Advanced | Stale account data after CPI; no reload before checks |
| [14](./vulnerabilities/14-create-account-dos/) | Create Account DoS | Intermediate | Pre-funded PDA blocks init (squatting/DoS) |
| [15](./vulnerabilities/15-owner-change-without-verification/) | Owner Change Without Verification | Advanced | No owner check before/after CPI |

## Framework Comparison

This repository demonstrates the same vulnerabilities in both **Anchor** and **Pinocchio** to highlight the different security approaches:

| Aspect | Anchor | Pinocchio |
|--------|--------|-----------|
| **Approach** | Declarative, macro-based | Imperative, manual |
| **Safety** | Compile-time constraints | Runtime checks |
| **Binary Size** | Larger (~100KB+) | Minimal (~10KB) |
| **Learning Curve** | Easier | Steeper |
| **Use Case** | Rapid development | Maximum performance |

See [docs/FRAMEWORK_COMPARISON.md](./docs/FRAMEWORK_COMPARISON.md) for detailed comparison.

## Project Structure

```
solana-security-examples/
├── README.md                    # This file
├── Cargo.toml                   # Workspace configuration
├── package.json                 # Node.js dependencies
│
├── docs/                        # Documentation
│   ├── FILE_TREE.md             # Canonical layout (instructions/, state, constants)
│   ├── VULNERABILITY_INDEX.md   # Quick reference
│   ├── FRAMEWORK_COMPARISON.md  # Anchor vs Pinocchio
│   ├── ANCHOR_SECURITY.md       # Anchor security patterns
│   ├── PINOCCHIO_SECURITY.md    # Pinocchio security patterns
│   └── TESTING_GUIDE.md         # How to run tests
│
├── scripts/                     # Utility scripts
│   ├── run-all-tests.sh
│   ├── build-all.sh
│   └── verify-examples.sh
│
├── vulnerabilities/             # Security examples
│   ├── 01-missing-signer-check/
│   │   ├── README.md            # Vulnerability explanation
│   │   ├── assets/
│   │   │   └── illustration.svg
│   │   ├── anchor/              # Anchor: programs/*/src/{lib,state,errors,instructions/}
│   ├── pinocchio/           # Pinocchio: src/{lib,constants,state,instructions/}
│   └── ...
└── shared/                      # Shared utilities
    ├── anchor-utils/
    └── pinocchio-utils/
```

Each example uses an `instructions/` folder for instruction logic, plus `state.rs` and (Pinocchio) `constants.rs` where applicable. See [docs/FILE_TREE.md](docs/FILE_TREE.md) for the canonical file tree.

## Test Output Example

Each vulnerability includes tests that demonstrate:

```
✓ VULNERABLE: attacker succeeds without proper authorization (proves exploit)
✗ SECURE: attacker rejected with proper error (proves fix works)
✓ BOTH: legitimate user succeeds with proper authorization
```

## Contributing

Contributions are welcome! Please ensure:

1. Each vulnerability has both Anchor and Pinocchio implementations
2. Structure follows the [canonical file tree](docs/FILE_TREE.md) (`instructions/` folder, `state.rs`, `constants` / `errors` where applicable)
3. Tests demonstrate both the exploit and the fix
4. Code includes clear inline comments
5. README follows the established template

## Resources

- [Solana Documentation](https://solana.com/docs)
- [Anchor Framework](https://www.anchor-lang.com/)
- [Pinocchio](https://github.com/anza-xyz/pinocchio)
- [Sealevel Attacks](https://github.com/coral-xyz/sealevel-attacks)
- [Solana Security Best Practices](https://solana.com/docs/programs/security)

## License

MIT License - See [LICENSE](./LICENSE) for details.
