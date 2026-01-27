use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

// VULNERABLE: No verification of CPI target program
pub fn process(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [_from, _to, _authority, token_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    
    // Calls whatever program is passed without verification!
    // Attacker can pass malicious program
    
    Ok(())
}
