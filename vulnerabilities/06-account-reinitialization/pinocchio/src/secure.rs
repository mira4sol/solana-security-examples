use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;
use crate::{VAULT_DISCRIMINATOR, ERROR_ALREADY_INITIALIZED};

// SECURE: Checks if already initialized before writing
pub fn process(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [vault, authority] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    
    let mut vault_data = vault.try_borrow_mut()?;
    
    // Check if already initialized
    if vault_data[0..8] == VAULT_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_ALREADY_INITIALIZED));
    }
    
    // Safe to initialize
    vault_data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    vault_data[8..40].copy_from_slice(authority.address().as_ref());
    
    Ok(())
}
