//! Missing Owner Check - Pinocchio Implementation
//!
//! This program demonstrates the missing owner check vulnerability
//! using the Pinocchio framework (v0.10.1).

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

// Account data layout
pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x4f, 0x57, 0x4e, 0x45, 0x52, 0x5f, 0x5f, 0x5f]; // "OWNER___"
pub const VAULT_SIZE: usize = 8 + 32 + 8 + 1;

// Custom errors
pub const ERROR_UNAUTHORIZED: u32 = 0;
pub const ERROR_OVERFLOW: u32 = 1;
pub const ERROR_INSUFFICIENT_FUNDS: u32 = 2;
pub const ERROR_INVALID_ACCOUNT: u32 = 3;
pub const ERROR_ALREADY_INITIALIZED: u32 = 4;
pub const ERROR_INVALID_OWNER: u32 = 5;

#[cfg(not(feature = "no-entrypoint"))]
mod entrypoint {
    pinocchio::program_entrypoint!(super::process_instruction);
    pinocchio::default_allocator!();
    pinocchio::nostd_panic_handler!();
}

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
        DEPOSIT => process_deposit(program_id, accounts, data),
        WITHDRAW_VULNERABLE => vulnerable::process_withdraw(accounts, data),
        WITHDRAW_SECURE => secure::process_withdraw(program_id, accounts, data),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

fn process_initialize(
    program_id: &Address,
    accounts: &[AccountView],
    _data: &[u8],
) -> ProgramResult {
    let [vault, authority, _payer, _system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !vault.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    // SAFETY: AccountView::owner() is safe to call in SBF context
    if unsafe { vault.owner() } != program_id {
        return Err(ProgramError::IllegalOwner);
    }

    let mut vault_data = vault.try_borrow_mut()?;

    if vault_data[0..8] == VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_ALREADY_INITIALIZED));
    }

    vault_data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    vault_data[8..40].copy_from_slice(authority.address().as_ref());
    vault_data[40..48].copy_from_slice(&0u64.to_le_bytes());
    vault_data[48] = 0;

    Ok(())
}

fn process_deposit(
    program_id: &Address,
    accounts: &[AccountView],
    data: &[u8],
) -> ProgramResult {
    let [vault] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    if !vault.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    // Even deposit checks owner in secure version
    // SAFETY: AccountView::owner() is safe to call in SBF context
    if unsafe { vault.owner() } != program_id {
        return Err(ProgramError::IllegalOwner);
    }

    let mut vault_data = vault.try_borrow_mut()?;

    if vault_data[0..8] != VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_INVALID_ACCOUNT));
    }

    let current_balance = u64::from_le_bytes(vault_data[40..48].try_into().unwrap());
    let new_balance = current_balance
        .checked_add(amount)
        .ok_or(ProgramError::Custom(ERROR_OVERFLOW))?;
    vault_data[40..48].copy_from_slice(&new_balance.to_le_bytes());

    Ok(())
}

pub fn get_vault_authority(vault_data: &[u8]) -> Address {
    let mut authority_bytes = [0u8; 32];
    authority_bytes.copy_from_slice(&vault_data[8..40]);
    Address::from(authority_bytes)
}

pub fn get_vault_balance(vault_data: &[u8]) -> u64 {
    u64::from_le_bytes(vault_data[40..48].try_into().unwrap())
}

pub fn set_vault_balance(vault_data: &mut [u8], balance: u64) {
    vault_data[40..48].copy_from_slice(&balance.to_le_bytes());
}
