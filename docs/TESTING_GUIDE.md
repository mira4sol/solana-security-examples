# Testing Guide

How to run and write tests for Solana Security Examples.

## Overview

Each vulnerability example includes tests that:
1. **Demonstrate the exploit** on vulnerable code
2. **Verify the fix** on secure code
3. **Confirm legitimate usage** works on both

## Running Tests

### All Tests

```bash
# Run all tests (Anchor + Pinocchio)
./scripts/run-all-tests.sh
```

### Pinocchio Tests Only

```bash
# Run all Pinocchio tests
cargo test --workspace

# Run tests for a specific vulnerability
cargo test -p missing-signer-check-pinocchio
```

### Anchor Tests Only

```bash
# Run all Anchor tests
./scripts/run-all-tests.sh --anchor-only

# Run tests for a specific vulnerability
cd vulnerabilities/01-missing-signer-check/anchor
anchor test
```

## Test Structure

### Expected Test Output

```
Running tests for: 01-missing-signer-check

  Pinocchio Tests:
    ✓ VULNERABLE: attacker withdraws without signing (proves exploit)
    ✗ SECURE: attacker rejected - MissingRequiredSignature (proves fix)
    ✓ BOTH: legitimate user can withdraw with signature

  Anchor Tests:
    ✓ VULNERABLE: allows unauthorized access without signer
    ✗ SECURE: rejects unauthorized access - Unauthorized
    ✓ BOTH: allows authorized access with valid signer

All tests passed!
```

## Writing Pinocchio Tests

Pinocchio tests use `mollusk-svm` for fast, in-process testing.

### Basic Test Structure

```rust
// tests/test.rs
use mollusk_svm::Mollusk;
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
};

// Import your program
use missing_signer_check_pinocchio::{
    process_instruction,
    WITHDRAW_VULNERABLE,
    WITHDRAW_SECURE,
};

fn setup() -> (Mollusk, Keypair, Pubkey) {
    let program_id = Pubkey::new_unique();
    let mollusk = Mollusk::new(&program_id, "missing_signer_check_pinocchio");
    let authority = Keypair::new();
    
    (mollusk, authority, program_id)
}

#[test]
fn test_vulnerable_allows_exploit() {
    let (mollusk, authority, program_id) = setup();
    
    // Create vault account
    let vault = Pubkey::new_unique();
    let vault_account = Account {
        lamports: 1_000_000,
        data: vec![0; 48], // Vault data
        owner: program_id,
        ..Account::default()
    };
    
    // Create instruction WITHOUT authority as signer
    let instruction = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new_readonly(authority.pubkey(), false), // NOT signing!
            AccountMeta::new(vault, false),
        ],
        data: vec![WITHDRAW_VULNERABLE, /* amount bytes */],
    };
    
    // Execute - should succeed (vulnerability!)
    let result = mollusk.process_instruction(
        &instruction,
        &[(authority.pubkey(), Account::default()), (vault, vault_account)],
    );
    
    assert!(result.is_ok(), "Exploit should succeed on vulnerable code");
}

#[test]
fn test_secure_blocks_exploit() {
    let (mollusk, authority, program_id) = setup();
    
    let vault = Pubkey::new_unique();
    let vault_account = Account {
        lamports: 1_000_000,
        data: vec![0; 48],
        owner: program_id,
        ..Account::default()
    };
    
    // Create instruction WITHOUT authority as signer
    let instruction = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new_readonly(authority.pubkey(), false), // NOT signing!
            AccountMeta::new(vault, false),
        ],
        data: vec![WITHDRAW_SECURE, /* amount bytes */],
    };
    
    // Execute - should fail (fix works!)
    let result = mollusk.process_instruction(
        &instruction,
        &[(authority.pubkey(), Account::default()), (vault, vault_account)],
    );
    
    assert!(result.is_err(), "Secure code should reject unsigned authority");
}

#[test]
fn test_legitimate_usage_works() {
    let (mollusk, authority, program_id) = setup();
    
    let vault = Pubkey::new_unique();
    let vault_account = Account {
        lamports: 1_000_000,
        data: vec![0; 48],
        owner: program_id,
        ..Account::default()
    };
    
    // Create instruction WITH authority as signer
    let instruction = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new_readonly(authority.pubkey(), true), // SIGNING
            AccountMeta::new(vault, false),
        ],
        data: vec![WITHDRAW_SECURE, /* amount bytes */],
    };
    
    // Execute - should succeed
    let result = mollusk.process_instruction(
        &instruction,
        &[(authority.pubkey(), Account::default()), (vault, vault_account)],
    );
    
    assert!(result.is_ok(), "Legitimate usage should succeed");
}
```

## Writing Anchor Tests

Anchor tests use TypeScript with `solana-bankrun`.

### Basic Test Structure

```typescript
// tests/test.ts
import { describe, it } from "mocha";
import { expect } from "chai";
import { startAnchor } from "solana-bankrun";
import { Program, AnchorProvider, BN } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";

describe("Missing Signer Check", () => {
  let program: Program;
  let provider: AnchorProvider;
  let authority: Keypair;
  let vault: PublicKey;

  before(async () => {
    // Start local validator with program
    const context = await startAnchor(".", [], []);
    provider = context.provider;
    program = context.program;
    
    authority = Keypair.generate();
    
    // Initialize vault
    [vault] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), authority.publicKey.toBuffer()],
      program.programId
    );
  });

  describe("VULNERABLE instruction", () => {
    it("allows unauthorized access without signer (proves exploit)", async () => {
      const attacker = Keypair.generate();
      
      // Call vulnerable instruction without authority signing
      // This should succeed - demonstrating the vulnerability
      await program.methods
        .withdrawVulnerable(new BN(100))
        .accounts({
          authority: authority.publicKey, // Not signing!
          vault: vault,
        })
        .signers([]) // No signers
        .rpc();
      
      // If we get here, the exploit worked
      console.log("✓ VULNERABLE: attacker withdrew without signing");
    });
  });

  describe("SECURE instruction", () => {
    it("rejects unauthorized access without signer (proves fix)", async () => {
      const attacker = Keypair.generate();
      
      try {
        // Call secure instruction without authority signing
        await program.methods
          .withdrawSecure(new BN(100))
          .accounts({
            authority: authority.publicKey, // Not signing!
            vault: vault,
          })
          .signers([]) // No signers
          .rpc();
        
        // Should not reach here
        expect.fail("Expected transaction to fail");
      } catch (error: any) {
        // Verify correct error
        expect(error.message).to.include("Signature verification failed");
        console.log("✓ SECURE: attacker rejected as expected");
      }
    });
  });

  describe("Legitimate usage", () => {
    it("allows authorized access with valid signer", async () => {
      // Call with proper authority signing
      await program.methods
        .withdrawSecure(new BN(100))
        .accounts({
          authority: authority.publicKey,
          vault: vault,
        })
        .signers([authority]) // Proper signer
        .rpc();
      
      console.log("✓ BOTH: legitimate user succeeded");
    });
  });
});
```

## Test Patterns

### Pattern 1: Exploit Demonstration

Show that vulnerable code can be exploited:

```typescript
it("VULNERABLE: demonstrates exploit", async () => {
  // Setup attack conditions
  const attacker = Keypair.generate();
  
  // Execute attack on vulnerable instruction
  const result = await callVulnerableInstruction(attacker);
  
  // Verify exploit succeeded
  expect(result.success).to.be.true;
  console.log("✓ Exploit succeeded - vulnerability confirmed");
});
```

### Pattern 2: Fix Verification

Show that secure code blocks the exploit:

```typescript
it("SECURE: blocks exploit", async () => {
  const attacker = Keypair.generate();
  
  try {
    await callSecureInstruction(attacker);
    expect.fail("Should have failed");
  } catch (error) {
    expect(error.message).to.include("ExpectedError");
    console.log("✓ Exploit blocked - fix verified");
  }
});
```

### Pattern 3: Legitimate Usage

Confirm normal operations work:

```typescript
it("BOTH: legitimate usage works", async () => {
  const legitimateUser = authority;
  
  // Should work on vulnerable code
  await callVulnerableInstruction(legitimateUser);
  
  // Should work on secure code
  await callSecureInstruction(legitimateUser);
  
  console.log("✓ Legitimate usage works on both");
});
```

## Debugging Tests

### Pinocchio

```rust
// Enable logging
use pinocchio_log::log;

pub fn process(accounts: &[AccountInfo]) -> ProgramResult {
    log!("Processing instruction");
    log!("Authority: {:?}", accounts[0].key());
    log!("Is signer: {}", accounts[0].is_signer());
    // ...
}
```

### Anchor

```typescript
// Enable verbose logging
import { setLogLevel } from "@solana/web3.js";
setLogLevel("debug");

// Log transaction details
console.log("Transaction signature:", txSignature);
console.log("Accounts:", accounts);
```

## Common Test Issues

### Issue: Account not found

```
Error: Account not found
```

**Solution**: Ensure account is created before use:
```typescript
// Create account first
await program.methods.initialize().accounts({...}).rpc();
// Then use it
await program.methods.withdraw().accounts({...}).rpc();
```

### Issue: Signature verification failed

```
Error: Signature verification failed
```

**Solution**: Add required signers:
```typescript
.signers([authority, payer])
```

### Issue: Custom program error

```
Error: custom program error: 0x1
```

**Solution**: Check error code mapping in program:
```rust
// 0x1 = 1 = ERROR_UNAUTHORIZED
```

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Test Security Examples

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          
      - name: Install Solana
        run: |
          sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
          echo "$HOME/.local/share/solana/install/active_release/bin" >> $GITHUB_PATH
          
      - name: Install Anchor
        run: npm install -g @coral-xyz/anchor-cli
        
      - name: Run Pinocchio tests
        run: cargo test --workspace
        
      - name: Run Anchor tests
        run: ./scripts/run-all-tests.sh
```
