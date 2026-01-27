//! Secure transfer instruction - With Duplicate Check
//!
//! ============================================================
//! FIX: Check for Duplicate Accounts
//! ============================================================
//!
//! FIX: Verify that source and destination are different accounts
//!      before processing the transfer.
//!
//! WHY: Same account as source/destination leads to logic errors.
//!      The transfer math assumes two different accounts.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{get_balance, set_balance, ERROR_DUPLICATE};

pub fn transfer(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [source, destination] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // ✅ SECURE: Check for duplicate accounts!
    // Reject if source == destination
    if source.address() == destination.address() {
        return Err(ProgramError::Custom(ERROR_DUPLICATE));
    }

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    let mut src_data = source.try_borrow_mut()?;
    let mut dst_data = destination.try_borrow_mut()?;

    let src_bal = get_balance(&src_data);
    let dst_bal = get_balance(&dst_data);

    // ✅ SECURE: Safe to operate - accounts are verified different
    set_balance(&mut src_data, src_bal - amount);
    set_balance(&mut dst_data, dst_bal + amount);

    Ok(())
}
