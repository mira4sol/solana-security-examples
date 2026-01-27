use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;
use crate::{TOKEN_PROGRAM_ID, ERROR_INVALID_PROGRAM};

// SECURE: Verifies CPI target is the expected program
pub fn process(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [_from, _to, _authority, token_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    
    // Verify the program is the real Token Program
    if token_program.address().as_ref() != TOKEN_PROGRAM_ID {
        return Err(ProgramError::Custom(ERROR_INVALID_PROGRAM));
    }
    
    // Safe to invoke
    Ok(())
}
