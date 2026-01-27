//! Missing Signer Check - Pinocchio Implementation
//!
//! This program demonstrates the missing signer check vulnerability
//! using the Pinocchio framework (v0.10.1).
//!
//! NOTE: This program requires `cargo build-sbf` for actual deployment.
//! Use `cargo check` for development and verification.

#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

pub mod secure;
pub mod vulnerable;

// Instruction discriminators
pub const INITIALIZE: u8 = 0;
pub const DEPOSIT: u8 = 1;
pub const WITHDRAW_VULNERABLE: u8 = 2;
pub const WITHDRAW_SECURE: u8 = 3;

// Account data layout for Vault
// [0..8]   - discriminator
// [8..40]  - authority (Address)
// [40..48] - balance (u64)
// [48]     - bump (u8)
pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x56, 0x41, 0x55, 0x4c, 0x54, 0x5f, 0x5f, 0x5f]; // "VAULT___"
pub const VAULT_SIZE: usize = 8 + 32 + 8 + 1; // 49 bytes

// Custom error codes
pub const ERROR_UNAUTHORIZED: u32 = 0;
pub const ERROR_OVERFLOW: u32 = 1;
pub const ERROR_INSUFFICIENT_FUNDS: u32 = 2;
pub const ERROR_INVALID_ACCOUNT: u32 = 3;
pub const ERROR_ALREADY_INITIALIZED: u32 = 4;

// Program entrypoint with no_std panic handler
#[cfg(not(feature = "no-entrypoint"))]
mod entrypoint {
    pinocchio::program_entrypoint!(super::process_instruction);
    pinocchio::default_allocator!();
    pinocchio::nostd_panic_handler!();
}

/// Program entrypoint
pub fn process_instruction(
    program_id: &Address,
    accounts: &[AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    let (&discriminator, data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    match discriminator {
        INITIALIZE => process_initialize(program_id, accounts, data),
        DEPOSIT => process_deposit(accounts, data),
        WITHDRAW_VULNERABLE => vulnerable::process_withdraw(accounts, data),
        WITHDRAW_SECURE => secure::process_withdraw(accounts, data),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

/// Initialize a new vault
fn process_initialize(
    program_id: &Address,
    accounts: &[AccountView],
    _data: &[u8],
) -> ProgramResult {
    let [vault, authority, _payer, _system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Verify vault is writable
    if !vault.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    // Verify vault is owned by this program
    // SAFETY: AccountView::owner() is safe to call in SBF context
    if unsafe { vault.owner() } != program_id {
        return Err(ProgramError::IllegalOwner);
    }

    // Get vault data
    let mut vault_data = vault.try_borrow_mut()?;

    // Check not already initialized
    if vault_data[0..8] == VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_ALREADY_INITIALIZED));
    }

    // Initialize vault
    vault_data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    vault_data[8..40].copy_from_slice(authority.address().as_ref());
    vault_data[40..48].copy_from_slice(&0u64.to_le_bytes()); // balance = 0
    vault_data[48] = 0; // bump (simplified)

    Ok(())
}

/// Deposit funds into the vault
fn process_deposit(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Parse amount
    if data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    // Verify vault is writable
    if !vault.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    // Get vault data
    let mut vault_data = vault.try_borrow_mut()?;

    // Verify discriminator
    if vault_data[0..8] != VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_INVALID_ACCOUNT));
    }

    // Update balance
    let current_balance = u64::from_le_bytes(vault_data[40..48].try_into().unwrap());
    let new_balance = current_balance
        .checked_add(amount)
        .ok_or(ProgramError::Custom(ERROR_OVERFLOW))?;
    vault_data[40..48].copy_from_slice(&new_balance.to_le_bytes());

    Ok(())
}

/// Helper to read vault authority
pub fn get_vault_authority(vault_data: &[u8]) -> Address {
    let mut authority_bytes = [0u8; 32];
    authority_bytes.copy_from_slice(&vault_data[8..40]);
    Address::from(authority_bytes)
}

/// Helper to read vault balance
pub fn get_vault_balance(vault_data: &[u8]) -> u64 {
    u64::from_le_bytes(vault_data[40..48].try_into().unwrap())
}

/// Helper to set vault balance
pub fn set_vault_balance(vault_data: &mut [u8], balance: u64) {
    vault_data[40..48].copy_from_slice(&balance.to_le_bytes());
}
