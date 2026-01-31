//! SECURE: Owner verified before and after CPI.

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::constants::ERROR_OWNER_CHANGED;

pub fn cpi(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [mutable, _cpi_target] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let owner_before = unsafe { mutable.owner() };
    // Simulate CPI; then verify owner unchanged.
    let owner_after = unsafe { mutable.owner() };
    if owner_after.as_ref() != owner_before.as_ref() {
        return Err(ProgramError::Custom(ERROR_OWNER_CHANGED));
    }
    Ok(())
}
