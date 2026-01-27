use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;
use crate::{VAULT_DISCRIMINATOR, ERROR_INVALID_TYPE};

// SECURE: Verifies discriminator before processing
pub fn process(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority] = accounts else { return Err(ProgramError::NotEnoughAccountKeys) };
    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());
    
    let mut vault_data = vault.try_borrow_mut()?;
    
    // ✅ SECURE: Verify this is actually a Vault account
    if vault_data[0..8] != VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_INVALID_TYPE));
    }
    
    let balance = u64::from_le_bytes(vault_data[40..48].try_into().unwrap());
    let new_balance = balance.checked_sub(amount).ok_or(ProgramError::InsufficientFunds)?;
    vault_data[40..48].copy_from_slice(&new_balance.to_le_bytes());
    Ok(())
}
