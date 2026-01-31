//! VULNERABLE: Account Reload After CPI
//! Uses balance check without reload after (simulated) CPI. Stale data can pass check.

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::constants::{MIN_BALANCE, ERROR_BALANCE_TOO_LOW};
use crate::state::get_amount;

pub fn transfer_and_check(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [from, _to, _authority, _token_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let data = from.try_borrow()?;
    let amount = get_amount(&data);
    drop(data);

    // Simulate CPI: in real scenario, token transfer would change from.amount.
    // VULNERABLE: We check without reload; stale amount used.
    if amount < MIN_BALANCE {
        return Err(ProgramError::Custom(ERROR_BALANCE_TOO_LOW));
    }
    Ok(())
}
