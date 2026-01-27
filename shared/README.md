# Shared Utilities

This folder contains shared utilities for testing Solana security examples.

## Contents

### anchor-utils/

Shared TypeScript utilities for Anchor tests:
- Common test setup helpers
- Account creation utilities
- Transaction builders

### pinocchio-utils/

Shared Rust utilities for Pinocchio tests:
- Common test fixtures
- Account setup helpers
- Instruction builders

## Usage

### Anchor Tests

```typescript
import { createTestVault, setupAttacker } from "../../shared/anchor-utils/src";

// Use in your tests
const vault = await createTestVault(provider);
const attacker = setupAttacker();
```

### Pinocchio Tests

```rust
use pinocchio_utils::{create_test_account, setup_test_context};

// Use in your tests
let ctx = setup_test_context();
let account = create_test_account(&ctx);
```
