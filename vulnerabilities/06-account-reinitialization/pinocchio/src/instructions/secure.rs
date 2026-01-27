//! Secure initialize instruction - With Reinitialization Check
//!
//! ============================================================
//! FIX: Initialization Check
//! ============================================================
//!
//! FIX: Check if the account is already initialized before writing.
//!      Reject reinitialization attempts.
//!
//! WHY: Once an account is initialized with an authority, it should
//!      not be possible to change that authority without proper
//!      authorization. Allowing reinitialization = account takeover.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{is_initialized, VAULT_DISCRIMINATOR, ERROR_ALREADY_INITIALIZED};

pub fn initialize(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [vault, authority] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let mut vault_data = vault.try_borrow_mut()?;

    // ✅ SECURE: Check if already initialized
    // Reject if discriminator is already set
    if is_initialized(&vault_data, &VAULT_DISCRIMINATOR) {
        return Err(ProgramError::Custom(ERROR_ALREADY_INITIALIZED));
    }

    // ✅ SECURE: Safe to initialize - account is fresh
    vault_data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    vault_data[8..40].copy_from_slice(authority.address().as_ref());

    Ok(())
}
