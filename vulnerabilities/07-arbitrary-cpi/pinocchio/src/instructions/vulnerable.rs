//! Vulnerable transfer instruction - Arbitrary CPI
//!
//! ============================================================
//! VULNERABILITY: Arbitrary CPI
//! ============================================================
//!
//! ISSUE: No verification of the CPI target program. The program
//!        will invoke whatever program is passed by the user.
//!
//! IMPACT: Attacker can pass a malicious program that looks like
//!         the Token Program but does something different, potentially
//!         stealing funds or performing unauthorized actions.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

pub fn transfer(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [_from, _to, _authority, _token_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // ⚠️ VULNERABLE: No verification of token_program!
    // We blindly trust whatever program is passed.
    // In a real scenario, we would invoke this program via CPI.
    //
    // An attacker could pass a malicious program that:
    // - Steals the funds instead of transferring
    // - Transfers to a different account
    // - Does nothing but returns success

    Ok(())
}
