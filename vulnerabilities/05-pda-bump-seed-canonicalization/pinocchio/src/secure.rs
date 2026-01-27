use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;
use crate::ERROR_INVALID_BUMP;

// SECURE: Verifies bump stored in account matches expected canonical bump
// NOTE: In production, use solana_program::pubkey::Pubkey::find_program_address
// to derive canonical bump. This simplified example shows the pattern.
pub fn process(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority, _payer, _system] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    
    // Expected canonical bump would be derived via find_program_address
    // For this example, we verify the stored bump matches expected
    let expected_bump = data[0];  // In production, derive this
    
    let vault_data = vault.try_borrow()?;
    let stored_bump = vault_data[48];
    
    // SECURE: Verify stored bump matches canonical
    if stored_bump != expected_bump {
        return Err(ProgramError::Custom(ERROR_INVALID_BUMP));
    }
    
    Ok(())
}
