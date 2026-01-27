# Account Data Matching

## Overview

Account data matching vulnerabilities occur when a program fails to verify that the data stored in an account matches expected values or relationships. This includes not verifying that accounts passed to an instruction are the ones the program expects.

## Severity

**Level**: Intermediate  
**Risk**: High

## The Vulnerability

### What Goes Wrong

Programs often expect specific accounts with specific relationships (e.g., a token account belonging to a specific mint, or a vault's authority matching a certain pubkey). Without verification, attackers can substitute different accounts that have valid structure but wrong relationships.

### Attack Scenario

1. Program expects a user's token account for a specific mint
2. Attacker passes their own token account for a different mint
3. Program doesn't verify the mint matches
4. Attacker receives tokens from wrong pool

### Real-World Impact

- Token theft through account substitution
- Unauthorized access to wrong pools/vaults
- Cross-contamination between different assets

## Code Comparison

### Vulnerable Code

| Anchor | Pinocchio |
|--------|-----------|
| `pub token_account: Account<'info, TokenAccount>` | No mint verification |
| Missing constraint verification | No relationship checks |

### Secure Code

| Anchor | Pinocchio |
|--------|-----------|
| `#[account(constraint = token_account.mint == expected_mint)]` | `if token_account_mint != expected_mint { ... }` |
| `has_one = mint` constraint | Explicit data verification |

## Framework Comparison

### How Anchor Handles This

```rust
#[derive(Accounts)]
pub struct SecureTransfer<'info> {
    #[account(
        mut,
        constraint = user_token.mint == pool.mint,
        constraint = user_token.owner == user.key()
    )]
    pub user_token: Account<'info, TokenAccount>,
}
```

### How Pinocchio Handles This

```rust
// Manually verify account data relationships
let token_data = token_account.try_borrow_data()?;
let mint = Pubkey::from(&token_data[0..32]);
if mint != expected_mint {
    return Err(ProgramError::InvalidAccountData);
}
```

## Running the Tests

```bash
# Anchor
cd anchor && anchor test

# Pinocchio
cd pinocchio && cargo test
```

## Illustration

![Account Data Matching](./assets/illustration.svg)
