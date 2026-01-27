use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

// VULNERABLE: Transfers lamports but doesn't zero data
pub fn process(accounts: &[AccountView]) -> ProgramResult {
    let [vault, _authority, destination] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    
    // Transfer lamports (simplified - in production use proper lamport transfer)
    let vault_lamports = vault.lamports();
    
    // NOTE: Pinocchio lamport manipulation requires unsafe or specific APIs
    // This is a simplified educational example showing the vulnerability pattern
    // Data NOT zeroed - vulnerable to revival!
    
    let _ = vault_lamports;  // Would transfer lamports here
    let _ = destination;
    
    Ok(())
}
