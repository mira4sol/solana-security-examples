//! Secure close instruction - With Data Zeroing
//!
//! ============================================================
//! FIX: Zero Account Data Before Closing
//! ============================================================
//!
//! FIX: Zero all account data before transferring lamports out.
//!      This prevents revival attacks.
//!
//! WHY: Even if the account is refunded in the same transaction,
//!      the data will be zeroed, making it appear uninitialized.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

pub fn close(accounts: &[AccountView]) -> ProgramResult {
    let [vault, _authority, destination] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Transfer lamports (simplified - in production use proper lamport transfer)
    let vault_lamports = vault.lamports();
    let _ = vault_lamports;
    let _ = destination;

    // ✅ SECURE: Zero all account data to prevent revival attacks!
    // Even if someone refunds this account, the data is gone.
    let mut vault_data = vault.try_borrow_mut()?;
    for byte in vault_data.iter_mut() {
        *byte = 0;
    }

    Ok(())
}
