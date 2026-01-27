//! Account state definitions for the PDA Bump Seed Canonicalization example
//!
//! Vault PDA Account Layout:
//! [0..8]   - discriminator (8 bytes)
//! [8..40]  - authority (32 bytes, Address)
//! [40..48] - balance (8 bytes, u64)
//! [48]     - bump (1 byte, u8) - should be canonical!

/// Read the bump from vault account data
#[inline]
pub fn get_vault_bump(vault_data: &[u8]) -> u8 {
    vault_data[48]
}

/// Write the bump to vault account data
#[inline]
pub fn set_vault_bump(vault_data: &mut [u8], bump: u8) {
    vault_data[48] = bump;
}
