//! Account state definitions for the Missing Signer Check example
//!
//! Vault Account Layout:
//! [0..8]   - discriminator (8 bytes)
//! [8..40]  - authority (32 bytes, Address)
//! [40..48] - balance (8 bytes, u64)
//! [48]     - bump (1 byte, u8)

use pinocchio::Address;

/// Read the authority from vault account data
#[inline]
pub fn get_vault_authority(vault_data: &[u8]) -> Address {
    let mut authority_bytes = [0u8; 32];
    authority_bytes.copy_from_slice(&vault_data[8..40]);
    Address::from(authority_bytes)
}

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
