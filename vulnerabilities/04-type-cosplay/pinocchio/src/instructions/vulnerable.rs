//! Vulnerable withdraw instruction - Type Cosplay
//!
//! ============================================================
//! VULNERABILITY: Type Cosplay
//! ============================================================
//!
//! ISSUE: No discriminator check - the program accepts any account
//!        that has data at the expected offsets, even if it's a
//!        completely different account type.
//!
//! IMPACT: Attacker can pass a User account instead of a Vault
//!         account. Since both have u64 at offset 40, the program
//!         will treat "points" as "balance" and allow withdrawal.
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

    // ⚠️ VULNERABLE: No discriminator verification!
    // We don't check if this is actually a Vault account.
    // An attacker could pass a User account here!
    let mut vault_data = vault.try_borrow_mut()?;

    let balance = get_vault_balance(&vault_data);
    let new_balance = balance
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;

    // ⚠️ This might be modifying a User's "points" instead of a Vault's "balance"!
    set_vault_balance(&mut vault_data, new_balance);

    Ok(())
}
