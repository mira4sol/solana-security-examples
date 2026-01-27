//! Vulnerable initialize instruction - Account Reinitialization
//!
//! ============================================================
//! VULNERABILITY: Account Reinitialization
//! ============================================================
//!
//! ISSUE: No check for existing initialization before writing data.
//!        The account can be reinitialized multiple times.
//!
//! IMPACT: Attacker can overwrite existing authority and take over
//!         an initialized account, stealing any associated funds.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::VAULT_DISCRIMINATOR;

pub fn initialize(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [vault, authority] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let mut vault_data = vault.try_borrow_mut()?;

    // ⚠️ VULNERABLE: Overwrites without checking if already initialized!
    // An attacker can reinitialize an existing vault and replace the authority
    vault_data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    vault_data[8..40].copy_from_slice(authority.address().as_ref());

    Ok(())
}
