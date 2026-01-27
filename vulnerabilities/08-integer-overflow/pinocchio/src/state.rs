//! Account state definitions for the Integer Overflow example
//!
//! Vault Account Layout:
//! [0..8]   - discriminator (8 bytes)
//! [8..40]  - authority (32 bytes, Address)
//! [40..48] - balance (8 bytes, u64)

/// Read the balance from vault account data
#[inline]
pub fn get_vault_balance(vault_data: &[u8]) -> u64 {
    u64::from_le_bytes(vault_data[40..48].try_into().unwrap())
}

/// Write the balance to vault account data
#[inline]
pub fn set_vault_balance(vault_data: &mut [u8], balance: u64) {
    vault_data[40..48].copy_from_slice(&balance.to_le_bytes());
}
