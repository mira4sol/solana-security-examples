//! Vulnerable transfer instruction - Duplicate Mutable Accounts
//!
//! ============================================================
//! VULNERABILITY: Duplicate Mutable Accounts
//! ============================================================
//!
//! ISSUE: No check for duplicate accounts. If source == destination,
//!        the borrow checker won't catch it at runtime since each
//!        AccountView is separate.
//!
//! IMPACT: The transfer logic fails silently or creates unexpected
//!         state. With same account as source/dest, the subtraction
//!         happens, then the addition overwrites with wrong value.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{get_balance, set_balance};

pub fn transfer(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [source, destination] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    // ⚠️ VULNERABLE: No check if source == destination!
    // If they're the same account, this logic breaks.

    let mut src_data = source.try_borrow_mut()?;
    let mut dst_data = destination.try_borrow_mut()?;

    let src_bal = get_balance(&src_data);
    let dst_bal = get_balance(&dst_data);

    // ⚠️ These operations on the same account produce wrong results!
    set_balance(&mut src_data, src_bal - amount);
    set_balance(&mut dst_data, dst_bal + amount);

    Ok(())
}
