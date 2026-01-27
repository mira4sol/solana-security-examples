use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;
use crate::ERROR_DUPLICATE;

// SECURE: Checks for duplicate accounts
pub fn process(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [source, destination] = accounts else { return Err(ProgramError::NotEnoughAccountKeys) };
    
    // Check for duplicate accounts!
    if source.address() == destination.address() {
        return Err(ProgramError::Custom(ERROR_DUPLICATE));
    }
    
    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());
    
    let mut src_data = source.try_borrow_mut()?;
    let mut dst_data = destination.try_borrow_mut()?;
    
    let src_bal = u64::from_le_bytes(src_data[0..8].try_into().unwrap());
    let dst_bal = u64::from_le_bytes(dst_data[0..8].try_into().unwrap());
    
    src_data[0..8].copy_from_slice(&(src_bal - amount).to_le_bytes());
    dst_data[0..8].copy_from_slice(&(dst_bal + amount).to_le_bytes());
    
    Ok(())
}
