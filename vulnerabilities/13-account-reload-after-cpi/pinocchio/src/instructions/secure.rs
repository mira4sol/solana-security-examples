//! SECURE: Account Reload After CPI
//! Re-reads account data after (simulated) CPI, then checks balance.

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::constants::{MIN_BALANCE, ERROR_BALANCE_TOO_LOW};
use crate::state::get_amount;

pub fn transfer_and_check(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [from, _to, _authority, _token_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // SECURE: Re-borrow (simulates reload) to get fresh data after CPI.
    let data = from.try_borrow()?;
    let amount = get_amount(&data);
    drop(data);

    if amount < MIN_BALANCE {
        return Err(ProgramError::Custom(ERROR_BALANCE_TOO_LOW));
    }
    Ok(())
}
