//! Secure withdraw instruction - With Checked Arithmetic
//!
//! ============================================================
//! FIX: Checked Arithmetic
//! ============================================================
//!
//! FIX: Use checked_sub/checked_add/checked_mul which return None
//!      on overflow/underflow instead of wrapping.
//!
//! WHY: Checked arithmetic ensures we detect and reject invalid
//!      operations. No silent wrapping = no unexpected balances.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{get_vault_balance, set_vault_balance, ERROR_OVERFLOW};

pub fn withdraw(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    let mut vault_data = vault.try_borrow_mut()?;
    let balance = get_vault_balance(&vault_data);

    // ✅ SECURE: checked_sub returns None on underflow
    // We convert None to an error instead of wrapping
    let new_balance = balance
        .checked_sub(amount)
        .ok_or(ProgramError::Custom(ERROR_OVERFLOW))?;

    set_vault_balance(&mut vault_data, new_balance);

    Ok(())
}
