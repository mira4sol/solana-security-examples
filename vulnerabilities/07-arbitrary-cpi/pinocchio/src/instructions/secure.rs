//! Secure transfer instruction - With CPI Target Verification
//!
//! ============================================================
//! FIX: CPI Target Verification
//! ============================================================
//!
//! FIX: Verify the CPI target program matches the expected program
//!      (e.g., SPL Token Program) before invoking.
//!
//! WHY: This ensures we only call trusted programs. A malicious
//!      program could steal funds or perform unauthorized actions.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{ERROR_INVALID_PROGRAM, TOKEN_PROGRAM_ID};

pub fn transfer(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [_from, _to, _authority, token_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // ✅ SECURE: Verify the program is the real Token Program
    // Only allow CPI to the expected program
    if token_program.address().as_ref() != TOKEN_PROGRAM_ID {
        return Err(ProgramError::Custom(ERROR_INVALID_PROGRAM));
    }

    // ✅ SECURE: Safe to invoke - we verified it's the Token Program
    // In a real scenario, we would invoke the Token Program via CPI here

    Ok(())
}
