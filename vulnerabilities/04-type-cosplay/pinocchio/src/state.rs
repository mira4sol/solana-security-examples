//! Account state definitions for the Type Cosplay example
//!
//! This example shows how different account types can have similar
//! layouts but different discriminators.
//!
//! Vault Account Layout:
//! [0..8]   - discriminator (8 bytes) = VAULT_DISCRIMINATOR
//! [8..40]  - authority (32 bytes, Address)
//! [40..48] - balance (8 bytes, u64)
//!
//! User Account Layout (similar but different purpose):
//! [0..8]   - discriminator (8 bytes) = USER_DISCRIMINATOR
//! [8..40]  - owner (32 bytes, Address)
//! [40..48] - points (8 bytes, u64) - could be confused with balance!

/// Read balance from vault account data (at offset 40)
#[inline]
pub fn get_vault_balance(vault_data: &[u8]) -> u64 {
    u64::from_le_bytes(vault_data[40..48].try_into().unwrap())
}

/// Write balance to vault account data (at offset 40)
#[inline]
pub fn set_vault_balance(vault_data: &mut [u8], balance: u64) {
    vault_data[40..48].copy_from_slice(&balance.to_le_bytes());
}
