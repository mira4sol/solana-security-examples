use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;
use crate::VAULT_DISCRIMINATOR;

// VULNERABLE: No check for existing initialization
pub fn process(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [vault, authority] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    
    let mut vault_data = vault.try_borrow_mut()?;
    
    // Overwrites without checking if already initialized!
    vault_data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    vault_data[8..40].copy_from_slice(authority.address().as_ref());
    
    Ok(())
}
