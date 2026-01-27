//! Secure withdraw instruction - With Type Verification
//!
//! ============================================================
//! FIX: Discriminator Verification
//! ============================================================
//!
//! FIX: Check the account's discriminator before processing to
//!      ensure we're working with the correct account type.
//!
//! WHY: Each account type should have a unique 8-byte discriminator
//!      at the start. By checking this, we prevent type confusion
//!      attacks where one account type is used in place of another.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{get_vault_balance, set_vault_balance, VAULT_DISCRIMINATOR, ERROR_INVALID_TYPE};

pub fn withdraw(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    let mut vault_data = vault.try_borrow_mut()?;

    // ✅ SECURE: Verify this is actually a Vault account
    // The discriminator check prevents type cosplay attacks
    if vault_data[0..8] != VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_INVALID_TYPE));
    }

    let balance = get_vault_balance(&vault_data);
    let new_balance = balance
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;

    // ✅ SECURE: We've verified this is a Vault, safe to modify
    set_vault_balance(&mut vault_data, new_balance);

    Ok(())
}
