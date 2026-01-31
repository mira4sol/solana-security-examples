//! VULNERABLE: Owner Change Without Verification. CPI with mutable account, no owner check.

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

pub fn cpi(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [_mutable, _cpi_target] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    Ok(())
}
