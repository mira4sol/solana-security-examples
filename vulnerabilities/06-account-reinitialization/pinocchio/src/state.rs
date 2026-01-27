//! Account state definitions for the Account Reinitialization example
//!
//! Vault Account Layout:
//! [0..8]   - discriminator (8 bytes) - set on initialization
//! [8..40]  - authority (32 bytes, Address)

use pinocchio::Address;

/// Check if vault is initialized by checking discriminator
#[inline]
pub fn is_initialized(vault_data: &[u8], discriminator: &[u8; 8]) -> bool {
    vault_data[0..8] == *discriminator
}

/// Read the authority from vault account data
#[inline]
pub fn get_vault_authority(vault_data: &[u8]) -> Address {
    let mut authority_bytes = [0u8; 32];
    authority_bytes.copy_from_slice(&vault_data[8..40]);
    Address::from(authority_bytes)
}
