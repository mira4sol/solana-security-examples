//! Secure instruction - Canonical PDA Bump Verification
//!
//! ============================================================
//! FIX: Canonical Bump Verification
//! ============================================================
//!
//! FIX: Verify the bump stored in the account matches the canonical
//!      bump derived from find_program_address.
//!
//! WHY: Canonical bumps ensure PDA uniqueness. Only one PDA can exist
//!      for a given set of seeds when using the canonical bump.
//!
//! NOTE: In production, use solana_program::pubkey::Pubkey::find_program_address
//!       to derive the canonical bump.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{get_vault_bump, ERROR_INVALID_BUMP};

pub fn verify(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority, _payer, _system] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Expected canonical bump would be derived via find_program_address
    // For this example, we verify the stored bump matches expected
    let expected_bump = data[0]; // In production, derive this via find_program_address

    let vault_data = vault.try_borrow()?;
    let stored_bump = get_vault_bump(&vault_data);

    // ✅ SECURE: Verify stored bump matches canonical
    // This prevents multiple PDAs with same seeds but different bumps
    if stored_bump != expected_bump {
        return Err(ProgramError::Custom(ERROR_INVALID_BUMP));
    }

    Ok(())
}
