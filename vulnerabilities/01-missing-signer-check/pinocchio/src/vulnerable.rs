use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::{
    get_vault_authority, get_vault_balance, set_vault_balance, ERROR_INSUFFICIENT_FUNDS,
    ERROR_INVALID_ACCOUNT, ERROR_OVERFLOW, ERROR_UNAUTHORIZED, VAULT_DISCRIMINATOR,
};

// ============================================================
// VULNERABLE: Missing Signer Check
// ============================================================
//
// ISSUE: This function does NOT verify that the authority account
//        has signed the transaction. We only check if the pubkey
//        matches, but anyone can pass any pubkey!
//
// IMPACT: Any attacker can withdraw funds by simply passing the
//         vault's authority pubkey without proving ownership.
//         Complete loss of funds is possible.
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

    // ⚠️ VULNERABLE: We check if the pubkey matches, but we DON'T
    // verify that the authority actually SIGNED this transaction!
    //
    // An attacker can pass the correct authority pubkey without
    // having the private key - the check below will pass!
    if *authority.address() != vault_authority {
        return Err(ProgramError::Custom(ERROR_UNAUTHORIZED));
    }

    // ⚠️ MISSING: We should check authority.is_signer() here!
    // Without this check, anyone can withdraw by passing the
    // authority pubkey without signing.

    // Check sufficient balance
    let current_balance = get_vault_balance(&vault_data);
    if current_balance < amount {
        return Err(ProgramError::Custom(ERROR_INSUFFICIENT_FUNDS));
    }

    // Calculate new balance
    let new_balance = current_balance
        .checked_sub(amount)
        .ok_or(ProgramError::Custom(ERROR_OVERFLOW))?;

    // ⚠️ This executes even though we never verified the signature!
    set_vault_balance(&mut vault_data, new_balance);

    // In a real program, we would transfer lamports here
    // For this demo, we just update the balance

    Ok(())
}
