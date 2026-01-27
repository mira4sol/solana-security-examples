//! Instruction handlers for the Missing Signer Check example

pub mod secure;
pub mod vulnerable;

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

use crate::{
    VAULT_DISCRIMINATOR, ERROR_ALREADY_INITIALIZED, ERROR_INVALID_ACCOUNT, ERROR_OVERFLOW,
};

/// Initialize a new vault
pub fn initialize(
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
    // SAFETY: owner() is safe to call in SBF context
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
pub fn deposit(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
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
