# Pinocchio Security Patterns

A comprehensive guide to security patterns in Pinocchio framework.

## Account Validation

Pinocchio requires manual validation of all accounts. This gives maximum control but requires careful attention.

### Signer Verification

```rust
use pinocchio::{
    account_info::AccountInfo,
    program_error::ProgramError,
    ProgramResult,
};

pub fn process_withdraw(accounts: &[AccountInfo]) -> ProgramResult {
    let [authority, vault, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // CRITICAL: Always verify signer
    if !authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    // Continue with withdrawal logic...
    Ok(())
}
```

### Owner Verification

```rust
pub fn process_transfer(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
) -> ProgramResult {
    let [source, destination, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Verify account is owned by this program
    if source.owner() != program_id {
        return Err(ProgramError::IllegalOwner);
    }

    // Verify account is owned by token program
    if destination.owner() != &spl_token::ID {
        return Err(ProgramError::IllegalOwner);
    }

    Ok(())
}
```

### PDA Verification

```rust
use pinocchio::pubkey::Pubkey;

pub fn process_with_pda(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
) -> ProgramResult {
    let [vault, authority, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Derive expected PDA
    let seeds = &[b"vault", authority.key().as_ref()];
    let (expected_pda, bump) = Pubkey::find_program_address(seeds, program_id);

    // Verify the account matches
    if vault.key() != &expected_pda {
        return Err(ProgramError::InvalidSeeds);
    }

    // Store bump for later use in CPI signing
    Ok(())
}
```

### Writable Verification

```rust
pub fn process_modify(accounts: &[AccountInfo]) -> ProgramResult {
    let [vault, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Verify account is writable
    if !vault.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    // Safe to modify
    let mut data = vault.try_borrow_mut_data()?;
    // ... modify data ...

    Ok(())
}
```

## Account Discriminators

Prevent type confusion by using discriminators:

```rust
// Define discriminators for each account type
pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x56, 0x41, 0x55, 0x4c, 0x54, 0x00, 0x00, 0x00]; // "VAULT\0\0\0"
pub const USER_DISCRIMINATOR: [u8; 8] = [0x55, 0x53, 0x45, 0x52, 0x00, 0x00, 0x00, 0x00]; // "USER\0\0\0\0"

pub fn verify_vault(account: &AccountInfo) -> ProgramResult {
    let data = account.try_borrow_data()?;
    
    if data.len() < 8 {
        return Err(ProgramError::InvalidAccountData);
    }
    
    if data[0..8] != VAULT_DISCRIMINATOR {
        return Err(ProgramError::InvalidAccountData);
    }
    
    Ok(())
}
```

## Safe Data Access

### Zero-Copy Access

```rust
use core::mem::size_of;

#[repr(C)]
pub struct Vault {
    pub discriminator: [u8; 8],
    pub authority: Pubkey,
    pub balance: u64,
}

impl Vault {
    pub const SIZE: usize = 8 + 32 + 8;
    
    /// Safely borrow vault data
    pub fn from_account(account: &AccountInfo) -> Result<&Self, ProgramError> {
        let data = account.try_borrow_data()?;
        
        if data.len() < Self::SIZE {
            return Err(ProgramError::InvalidAccountData);
        }
        
        // Verify alignment and cast
        let vault = unsafe { &*(data.as_ptr() as *const Self) };
        
        // Verify discriminator
        if vault.discriminator != VAULT_DISCRIMINATOR {
            return Err(ProgramError::InvalidAccountData);
        }
        
        Ok(vault)
    }
}
```

### Safe Mutable Access

```rust
impl Vault {
    pub fn from_account_mut(account: &AccountInfo) -> Result<&mut Self, ProgramError> {
        // Verify writable
        if !account.is_writable() {
            return Err(ProgramError::InvalidAccountData);
        }
        
        let mut data = account.try_borrow_mut_data()?;
        
        if data.len() < Self::SIZE {
            return Err(ProgramError::InvalidAccountData);
        }
        
        let vault = unsafe { &mut *(data.as_mut_ptr() as *mut Self) };
        
        if vault.discriminator != VAULT_DISCRIMINATOR {
            return Err(ProgramError::InvalidAccountData);
        }
        
        Ok(vault)
    }
}
```

## Arithmetic Safety

Always use checked arithmetic:

```rust
use pinocchio::program_error::ProgramError;

pub const ERROR_OVERFLOW: u32 = 100;

/// Safe addition
pub fn safe_add(a: u64, b: u64) -> Result<u64, ProgramError> {
    a.checked_add(b).ok_or(ProgramError::Custom(ERROR_OVERFLOW))
}

/// Safe subtraction
pub fn safe_sub(a: u64, b: u64) -> Result<u64, ProgramError> {
    a.checked_sub(b).ok_or(ProgramError::Custom(ERROR_OVERFLOW))
}

/// Safe multiplication
pub fn safe_mul(a: u64, b: u64) -> Result<u64, ProgramError> {
    a.checked_mul(b).ok_or(ProgramError::Custom(ERROR_OVERFLOW))
}

// Usage
pub fn process_withdraw(accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let vault = Vault::from_account_mut(&accounts[0])?;
    
    // Safe arithmetic
    vault.balance = safe_sub(vault.balance, amount)?;
    
    Ok(())
}
```

## CPI Security

### Validate Target Program

```rust
use pinocchio::instruction::{AccountMeta, Instruction};
use pinocchio::sysvars::Sysvar;

pub fn secure_cpi(
    accounts: &[AccountInfo],
    expected_program: &Pubkey,
) -> ProgramResult {
    let [target_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // CRITICAL: Verify target program
    if target_program.key() != expected_program {
        return Err(ProgramError::IncorrectProgramId);
    }

    // Now safe to invoke
    Ok(())
}
```

### CPI with PDA Signing

```rust
use pinocchio::instruction::invoke_signed;

pub fn cpi_with_pda_signer(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    amount: u64,
) -> ProgramResult {
    let [vault, destination, token_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Derive PDA seeds
    let bump = 255; // Should be stored/derived
    let seeds = &[b"vault".as_ref(), &[bump]];
    let signer_seeds = &[&seeds[..]];

    // Build instruction
    let ix = spl_token::instruction::transfer(
        token_program.key(),
        vault.key(),
        destination.key(),
        vault.key(), // PDA as authority
        &[],
        amount,
    )?;

    // Invoke with PDA signer
    invoke_signed(
        &ix,
        &[vault.clone(), destination.clone(), token_program.clone()],
        signer_seeds,
    )?;

    Ok(())
}
```

## Account Initialization

### Safe Initialization

```rust
pub fn initialize_vault(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
) -> ProgramResult {
    let [vault, payer, system_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Verify not already initialized
    if !vault.data_is_empty() {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    // Create account
    let rent = Rent::get()?;
    let space = Vault::SIZE;
    let lamports = rent.minimum_balance(space);

    invoke(
        &system_instruction::create_account(
            payer.key(),
            vault.key(),
            lamports,
            space as u64,
            program_id,
        ),
        &[payer.clone(), vault.clone(), system_program.clone()],
    )?;

    // Initialize data
    let mut vault_data = vault.try_borrow_mut_data()?;
    vault_data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    // ... initialize other fields ...

    Ok(())
}
```

### Prevent Reinitialization

```rust
pub fn initialize(accounts: &[AccountInfo]) -> ProgramResult {
    let [account, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let data = account.try_borrow_data()?;

    // Check discriminator is unset (zeros)
    if data[0..8] != [0u8; 8] {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    // Safe to initialize...
    Ok(())
}
```

## Closing Accounts

### Safe Account Closure

```rust
pub fn close_vault(accounts: &[AccountInfo]) -> ProgramResult {
    let [vault, destination, authority, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Verify authority
    if !authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    // Verify vault authority
    let vault_data = Vault::from_account(vault)?;
    if vault_data.authority != *authority.key() {
        return Err(ProgramError::Custom(ERROR_UNAUTHORIZED));
    }

    // Transfer lamports to destination
    let dest_lamports = destination.lamports();
    let vault_lamports = vault.lamports();
    
    **destination.try_borrow_mut_lamports()? = dest_lamports
        .checked_add(vault_lamports)
        .ok_or(ProgramError::Custom(ERROR_OVERFLOW))?;
    **vault.try_borrow_mut_lamports()? = 0;

    // Zero account data to prevent revival
    let mut vault_data = vault.try_borrow_mut_data()?;
    vault_data.fill(0);

    Ok(())
}
```

## Duplicate Account Detection

```rust
pub fn process_swap(accounts: &[AccountInfo]) -> ProgramResult {
    let [source, destination, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Check for duplicate accounts
    if source.key() == destination.key() {
        return Err(ProgramError::Custom(ERROR_DUPLICATE_ACCOUNTS));
    }

    // Safe to proceed with swap...
    Ok(())
}
```

## Error Handling Pattern

```rust
// Define custom errors
pub mod errors {
    pub const UNAUTHORIZED: u32 = 0;
    pub const INVALID_OWNER: u32 = 1;
    pub const ALREADY_INITIALIZED: u32 = 2;
    pub const NOT_INITIALIZED: u32 = 3;
    pub const INVALID_PDA: u32 = 4;
    pub const OVERFLOW: u32 = 5;
    pub const INVALID_DATA: u32 = 6;
    pub const DUPLICATE_ACCOUNTS: u32 = 7;
}

// Usage
if !authority.is_signer() {
    return Err(ProgramError::Custom(errors::UNAUTHORIZED));
}
```

## Security Checklist

Before deploying a Pinocchio program:

- [ ] All authority accounts check `is_signer()`
- [ ] All accounts verify `owner()` matches expected
- [ ] PDAs are verified with `find_program_address()`
- [ ] Mutable accounts verify `is_writable()`
- [ ] Account types use discriminators
- [ ] All arithmetic uses checked operations
- [ ] Account initialization checks for existing data
- [ ] Account closure zeros data and transfers lamports
- [ ] Duplicate accounts are detected
- [ ] CPI targets are validated
- [ ] Tests cover all exploit scenarios
