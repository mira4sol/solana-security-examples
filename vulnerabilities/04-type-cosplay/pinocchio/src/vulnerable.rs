use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

// VULNERABLE: No discriminator check - accepts any account type
pub fn process(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [vault, _authority] = accounts else { return Err(ProgramError::NotEnoughAccountKeys) };
    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());
    
    // ⚠️ VULNERABLE: No discriminator verification!
    let mut vault_data = vault.try_borrow_mut()?;
    let balance = u64::from_le_bytes(vault_data[40..48].try_into().unwrap());
    let new_balance = balance.checked_sub(amount).ok_or(ProgramError::InsufficientFunds)?;
    vault_data[40..48].copy_from_slice(&new_balance.to_le_bytes());
    Ok(())
}
