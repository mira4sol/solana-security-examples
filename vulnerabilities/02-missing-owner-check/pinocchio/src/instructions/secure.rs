//! Secure withdraw instruction - With Owner Check
//!
//! ============================================================
//! FIX: Proper Owner Verification
//! ============================================================
//!
//! FIX: We explicitly check that the vault account is owned by
//!      this program using vault.owner() == program_id.
//!
//! WHY: This ensures that only accounts created by our program
//!      (with correct initialization) can be used. Attackers
//!      cannot use fake accounts from other programs.
//!
//! ============================================================

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

use crate::{
    get_vault_authority, get_vault_balance, set_vault_balance,
    ERROR_INSUFFICIENT_FUNDS, ERROR_INVALID_ACCOUNT, ERROR_OVERFLOW, ERROR_UNAUTHORIZED,
    VAULT_DISCRIMINATOR,
};

pub fn withdraw(
    program_id: &Address,
    accounts: &[AccountView],
    data: &[u8],
) -> ProgramResult {
    let [authority, vault] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    if !authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    // ✅ SECURE: First, verify the vault is owned by this program!
    // This is the critical fix - accounts from other programs are rejected.
    // SAFETY: owner() is safe to call in SBF context
    if unsafe { vault.owner() } != program_id {
        return Err(ProgramError::IllegalOwner);
    }

    if !vault.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    let mut vault_data = vault.try_borrow_mut()?;

    // Check discriminator
    if vault_data[0..8] != VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_INVALID_ACCOUNT));
    }

    // ✅ SECURE: Now we know this is our account, so authority is trustworthy
    let vault_authority = get_vault_authority(&vault_data);

    if *authority.address() != vault_authority {
        return Err(ProgramError::Custom(ERROR_UNAUTHORIZED));
    }

    let current_balance = get_vault_balance(&vault_data);
    if current_balance < amount {
        return Err(ProgramError::Custom(ERROR_INSUFFICIENT_FUNDS));
    }

    let new_balance = current_balance
        .checked_sub(amount)
        .ok_or(ProgramError::Custom(ERROR_OVERFLOW))?;

    // ✅ SECURE: Safe to modify - we verified ownership
    set_vault_balance(&mut vault_data, new_balance);

    Ok(())
}
