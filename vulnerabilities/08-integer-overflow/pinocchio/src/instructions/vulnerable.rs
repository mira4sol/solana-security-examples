//! Vulnerable withdraw instruction - Integer Overflow/Underflow
//!
//! ============================================================
//! VULNERABILITY: Integer Overflow/Underflow
//! ============================================================
//!
//! ISSUE: Uses unchecked arithmetic operations. In Rust, debug
//!        mode panics on overflow, but release mode wraps around!
//!
//! IMPACT: Attacker can withdraw more than the balance:
//!         - balance = 100, amount = 200
//!         - 100 - 200 wraps to u64::MAX - 99 (huge number!)
//!         - Attacker gets credited with massive balance
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{get_vault_balance, set_vault_balance};

pub fn withdraw(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    let mut vault_data = vault.try_borrow_mut()?;
    let balance = get_vault_balance(&vault_data);

    // ⚠️ VULNERABLE: Unchecked subtraction!
    // In release mode, this wraps around instead of panicking.
    // If amount > balance, result becomes a huge number!
    let new_balance = balance - amount;

    set_vault_balance(&mut vault_data, new_balance);

    Ok(())
}
