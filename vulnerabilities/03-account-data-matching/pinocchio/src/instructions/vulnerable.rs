//! Vulnerable deposit instruction - Missing Account Data Matching
//!
//! ============================================================
//! VULNERABILITY: Account Data Matching
//! ============================================================
//!
//! ISSUE: No verification that token account's mint matches pool's mint.
//!        The program accepts any token account without checking if the
//!        token type matches what the pool expects.
//!
//! IMPACT: Attacker can use wrong token accounts to manipulate pool
//!         balances or steal funds by using worthless tokens.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::set_pool_balance;

pub fn deposit(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [pool, _user_token_account, _user] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    // ⚠️ VULNERABLE: We don't verify user_token_account.mint == pool.mint!
    // Attacker can pass any token account - we blindly trust it.
    // This could allow depositing worthless tokens into the pool.

    let mut pool_data = pool.try_borrow_mut()?;
    let current = u64::from_le_bytes(pool_data[72..80].try_into().unwrap());
    let new_balance = current
        .checked_add(amount)
        .ok_or(ProgramError::InvalidInstructionData)?;
    set_pool_balance(&mut pool_data, new_balance);

    Ok(())
}
