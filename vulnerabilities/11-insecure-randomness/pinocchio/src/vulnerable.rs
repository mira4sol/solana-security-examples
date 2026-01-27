use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

// VULNERABLE: Uses predictable data for randomness
pub fn process(accounts: &[AccountView]) -> ProgramResult {
    let [game, _player, clock_sysvar] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    
    // Parse slot from clock sysvar data (slot is at offset 0, 8 bytes)
    let clock_data = clock_sysvar.try_borrow()?;
    let slot = u64::from_le_bytes(clock_data[0..8].try_into().unwrap());
    
    // INSECURE: slot is predictable!
    let random = slot % 100;
    
    let mut game_data = game.try_borrow_mut()?;
    game_data[32..40].copy_from_slice(&random.to_le_bytes());
    
    Ok(())
}
