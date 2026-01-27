//! Vulnerable withdraw instruction - Missing Owner Check
//!
//! ============================================================
//! VULNERABILITY: Missing Owner Check
//! ============================================================
//!
//! ISSUE: This function does NOT verify that the vault account is
//!        owned by this program. An attacker can create a fake
//!        account owned by System Program with malicious data.
//!
//! IMPACT: Complete theft - attacker creates fake vault with
//!         themselves as authority and withdraws from real vault.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{
    get_vault_authority, get_vault_balance, set_vault_balance,
    ERROR_INSUFFICIENT_FUNDS, ERROR_INVALID_ACCOUNT, ERROR_OVERFLOW, ERROR_UNAUTHORIZED,
    VAULT_DISCRIMINATOR,
};

pub fn withdraw(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [authority, vault] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    if !authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    if !vault.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    // ⚠️ VULNERABLE: We don't check vault.owner()!
    // An attacker can pass an account owned by ANY program
    // (like System Program) with fake data.

    let mut vault_data = vault.try_borrow_mut()?;

    // Check discriminator (but attacker can set this too!)
    if vault_data[0..8] != VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_INVALID_ACCOUNT));
    }

    // Get authority from vault data
    // ⚠️ Attacker controls this data, so they can set themselves as authority!
    let vault_authority = get_vault_authority(&vault_data);

    if *authority.address() != vault_authority {
        return Err(ProgramError::Custom(ERROR_UNAUTHORIZED));
    }

    let current_balance = get_vault_balance(&vault_data);
    if current_balance < amount {
        return Err(ProgramError::Custom(ERROR_INSUFFICIENT_FUNDS));
    }

    let new_balance = current_balance
        .checked_sub(amount)
        .ok_or(ProgramError::Custom(ERROR_OVERFLOW))?;

    // ⚠️ This modifies what could be a fake account!
    set_vault_balance(&mut vault_data, new_balance);

    Ok(())
}
