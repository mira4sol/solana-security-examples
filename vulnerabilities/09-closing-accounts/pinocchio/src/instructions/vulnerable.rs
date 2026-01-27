//! Vulnerable close instruction - Account Closing
//!
//! ============================================================
//! VULNERABILITY: Improper Account Closing
//! ============================================================
//!
//! ISSUE: Transfers lamports but doesn't zero the account data.
//!        The account can be "revived" within the same transaction
//!        by re-funding it.
//!
//! IMPACT: Account revival attacks - the closed account retains its
//!         data and can be used again, potentially bypassing checks
//!         that expect the account to be fresh/uninitialized.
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

    // NOTE: Pinocchio lamport manipulation requires specific APIs
    // This is a simplified educational example showing the vulnerability pattern
    let _ = vault_lamports;
    let _ = destination;

    // ⚠️ VULNERABLE: Data NOT zeroed!
    // If the account is refunded in the same transaction,
    // it "revives" with all its original data intact.

    Ok(())
}
