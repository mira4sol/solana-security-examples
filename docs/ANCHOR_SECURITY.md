# Anchor Security Patterns

A comprehensive guide to security patterns in Anchor framework.

## Account Constraints

Anchor provides declarative constraints that automatically validate accounts.

### Signer Constraint

```rust
#[derive(Accounts)]
pub struct SecureWithdraw<'info> {
    /// The authority must sign the transaction
    pub authority: Signer<'info>,
}
```

### Owner Constraint

```rust
#[derive(Accounts)]
pub struct SecureTransfer<'info> {
    /// Verify account is owned by a specific program
    #[account(owner = token::ID)]
    pub token_account: AccountInfo<'info>,
}
```

### Seeds and Bump Constraint

```rust
#[derive(Accounts)]
pub struct SecurePDA<'info> {
    /// Verify PDA derivation with canonical bump
    #[account(
        seeds = [b"vault", authority.key().as_ref()],
        bump = vault.bump,  // Store and verify bump
    )]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}
```

### Has One Constraint

```rust
#[derive(Accounts)]
pub struct SecureAccess<'info> {
    /// Verify vault.authority == authority.key()
    #[account(has_one = authority)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}
```

### Mut Constraint

```rust
#[derive(Accounts)]
pub struct SecureModify<'info> {
    /// Only mark as mutable if modification is needed
    #[account(mut)]
    pub vault: Account<'info, Vault>,
}
```

### Close Constraint

```rust
#[derive(Accounts)]
pub struct SecureClose<'info> {
    /// Properly close account, transferring lamports to destination
    #[account(
        mut,
        close = destination,
        has_one = authority,
    )]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    /// CHECK: Destination for rent lamports
    #[account(mut)]
    pub destination: AccountInfo<'info>,
}
```

### Realloc Constraint

```rust
#[derive(Accounts)]
pub struct SecureRealloc<'info> {
    #[account(
        mut,
        realloc = new_size,
        realloc::payer = payer,
        realloc::zero = false,
    )]
    pub data_account: Account<'info, DataAccount>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
```

## Account Types

### Account<'info, T>

Deserializes and validates account data:

```rust
#[derive(Accounts)]
pub struct Example<'info> {
    /// Automatically verifies:
    /// - Account owner matches program ID
    /// - Discriminator matches T
    /// - Data deserializes to T
    pub vault: Account<'info, Vault>,
}
```

### Signer<'info>

Enforces signature verification:

```rust
#[derive(Accounts)]
pub struct Example<'info> {
    /// Transaction must include signature from this account
    pub authority: Signer<'info>,
}
```

### Program<'info, T>

Validates program accounts:

```rust
#[derive(Accounts)]
pub struct Example<'info> {
    /// Verifies this is the System Program
    pub system_program: Program<'info, System>,
    /// Verifies this is the Token Program
    pub token_program: Program<'info, Token>,
}
```

### UncheckedAccount<'info>

For accounts that need manual validation:

```rust
#[derive(Accounts)]
pub struct Example<'info> {
    /// CHECK: Manually validated in instruction
    pub unchecked: UncheckedAccount<'info>,
}
```

**Warning**: Always add a `/// CHECK:` comment explaining why it's safe.

## Custom Error Handling

```rust
#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized: caller is not the authority")]
    Unauthorized,
    
    #[msg("Insufficient funds: balance too low")]
    InsufficientFunds,
    
    #[msg("Invalid state: account already initialized")]
    AlreadyInitialized,
    
    #[msg("Arithmetic overflow detected")]
    Overflow,
}
```

Usage:

```rust
pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    require!(
        vault.balance >= amount,
        ErrorCode::InsufficientFunds
    );
    
    vault.balance = vault.balance
        .checked_sub(amount)
        .ok_or(ErrorCode::Overflow)?;
    
    Ok(())
}
```

## Access Control Patterns

### Authority Pattern

```rust
#[account]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

#[derive(Accounts)]
pub struct AdminAction<'info> {
    #[account(
        mut,
        has_one = authority,  // Enforces authority check
    )]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}
```

### Multi-sig Pattern

```rust
#[account]
pub struct MultiSig {
    pub signers: Vec<Pubkey>,
    pub threshold: u8,
}

pub fn execute(ctx: Context<Execute>) -> Result<()> {
    let multisig = &ctx.accounts.multisig;
    let signers = &ctx.remaining_accounts;
    
    let valid_signers = signers
        .iter()
        .filter(|s| s.is_signer && multisig.signers.contains(s.key))
        .count();
    
    require!(
        valid_signers >= multisig.threshold as usize,
        ErrorCode::NotEnoughSigners
    );
    
    Ok(())
}
```

## CPI Security

### Validate Target Program

```rust
#[derive(Accounts)]
pub struct SecureCPI<'info> {
    /// Validates this is the correct program
    pub target_program: Program<'info, TargetProgram>,
}
```

### CPI with Signer Seeds

```rust
pub fn cpi_with_pda(ctx: Context<CpiWithPda>) -> Result<()> {
    let seeds = &[
        b"vault".as_ref(),
        ctx.accounts.authority.key.as_ref(),
        &[ctx.accounts.vault.bump],
    ];
    let signer_seeds = &[&seeds[..]];
    
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.vault_token.to_account_info(),
            to: ctx.accounts.destination.to_account_info(),
            authority: ctx.accounts.vault.to_account_info(),
        },
        signer_seeds,
    );
    
    token::transfer(cpi_ctx, amount)?;
    Ok(())
}
```

## Arithmetic Safety

Always use checked arithmetic:

```rust
pub fn update_balance(ctx: Context<Update>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // Safe addition
    vault.balance = vault.balance
        .checked_add(amount)
        .ok_or(ErrorCode::Overflow)?;
    
    // Safe subtraction
    vault.balance = vault.balance
        .checked_sub(amount)
        .ok_or(ErrorCode::Underflow)?;
    
    // Safe multiplication
    let total = amount
        .checked_mul(rate)
        .ok_or(ErrorCode::Overflow)?;
    
    Ok(())
}
```

## Common Pitfalls

### 1. Forgetting `mut`

```rust
// WRONG: Can't modify vault
#[account]
pub vault: Account<'info, Vault>,

// CORRECT
#[account(mut)]
pub vault: Account<'info, Vault>,
```

### 2. Missing Signer Check

```rust
// WRONG: Anyone can call
pub authority: AccountInfo<'info>,

// CORRECT
pub authority: Signer<'info>,
```

### 3. Unchecked Account Without Comment

```rust
// WRONG: No explanation why unchecked is safe
pub unchecked: UncheckedAccount<'info>,

// CORRECT
/// CHECK: This account is validated in the instruction logic
pub unchecked: UncheckedAccount<'info>,
```

### 4. Not Validating PDA Bump

```rust
// RISKY: Accepts any valid bump
#[account(seeds = [b"vault"], bump)]
pub vault: Account<'info, Vault>,

// SAFER: Uses stored canonical bump
#[account(seeds = [b"vault"], bump = vault.bump)]
pub vault: Account<'info, Vault>,
```

## Security Checklist

Before deploying an Anchor program:

- [ ] All authority accounts use `Signer<'info>`
- [ ] All modifiable accounts have `#[account(mut)]`
- [ ] PDAs use stored canonical bumps
- [ ] `has_one` constraints validate relationships
- [ ] All arithmetic uses checked operations
- [ ] Account closures use `close` constraint
- [ ] CPIs validate target programs
- [ ] `UncheckedAccount` has `/// CHECK:` comments
- [ ] Custom errors are descriptive
- [ ] Tests cover exploit scenarios
