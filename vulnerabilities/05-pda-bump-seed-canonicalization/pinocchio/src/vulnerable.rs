use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

// VULNERABLE: Accepts user-provided bump without canonical verification
pub fn process(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority, _payer, _system] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    
    // User provides bump in instruction data
    let user_bump = data[0];
    
    // VULNERABLE: Stores user-provided bump without verifying it's canonical!
    // Multiple bumps can produce valid PDAs - only bump=255 (or highest) is canonical
    let mut vault_data = vault.try_borrow_mut()?;
    vault_data[48] = user_bump;  // Stores potentially non-canonical bump
    
    Ok(())
}
