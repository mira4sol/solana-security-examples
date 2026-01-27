use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{
    get_vault_authority, get_vault_balance, set_vault_balance, ERROR_INSUFFICIENT_FUNDS,
    ERROR_INVALID_ACCOUNT, ERROR_OVERFLOW, ERROR_UNAUTHORIZED, VAULT_DISCRIMINATOR,
};

// ============================================================
// SECURE: Missing Signer Check - Fixed
// ============================================================
//
// FIX: We explicitly check that the authority account has signed
//      the transaction using the is_signer() method.
//
// WHY: This ensures that whoever is calling this function actually
//      controls the authority account's private key. Without this,
//      anyone could pass any pubkey and withdraw funds.
//
// ============================================================

pub fn process_withdraw(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [authority, vault] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Parse amount from instruction data
    if data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    // ✅ SECURE: First, verify that the authority has signed!
    // This is the critical fix - we check is_signer() before anything else.
    // If the authority hasn't signed, we reject immediately.
    if !authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    // Verify vault is writable
    if !vault.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    // Get vault data
    let mut vault_data = vault.try_borrow_mut()?;

    // Verify discriminator
    if vault_data[0..8] != VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_INVALID_ACCOUNT));
    }

    // Get vault authority
    let vault_authority = get_vault_authority(&vault_data);

    // ✅ SECURE: Now verify the signer matches the vault's authority
    // This is a two-step verification:
    // 1. We verified authority signed (above)
    // 2. We verify the signer is THE authority for this vault
    if *authority.address() != vault_authority {
        return Err(ProgramError::Custom(ERROR_UNAUTHORIZED));
    }

    // Check sufficient balance
    let current_balance = get_vault_balance(&vault_data);
    if current_balance < amount {
        return Err(ProgramError::Custom(ERROR_INSUFFICIENT_FUNDS));
    }

    // Calculate new balance
    let new_balance = current_balance
        .checked_sub(amount)
        .ok_or(ProgramError::Custom(ERROR_OVERFLOW))?;

    // ✅ SECURE: Safe to update - authority is verified as signer
    set_vault_balance(&mut vault_data, new_balance);

    // In a real program, we would transfer lamports here
    // For this demo, we just update the balance

    Ok(())
}
