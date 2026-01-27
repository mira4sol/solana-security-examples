//! Vulnerable instruction - Non-Canonical PDA Bump
//!
//! ============================================================
//! VULNERABILITY: PDA Bump Seed Canonicalization
//! ============================================================
//!
//! ISSUE: Accepts user-provided bump without verifying it's the
//!        canonical (highest valid) bump seed.
//!
//! IMPACT: Multiple valid bumps exist for the same PDA seeds.
//!         Attacker could create multiple PDAs with same seeds but
//!         different bumps, potentially bypassing uniqueness checks.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::set_vault_bump;

pub fn initialize(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority, _payer, _system] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // User provides bump in instruction data
    let user_bump = data[0];

    // ⚠️ VULNERABLE: Stores user-provided bump without verifying it's canonical!
    // Multiple bumps can produce valid PDAs - only the highest valid bump is canonical.
    // find_program_address() returns the canonical bump (tries 255, 254, 253... until valid)
    let mut vault_data = vault.try_borrow_mut()?;
    set_vault_bump(&mut vault_data, user_bump); // Stores potentially non-canonical bump

    Ok(())
}
