//! Account state definitions for the Account Data Matching example
//!
//! Pool Account Layout:
//! [0..8]   - discriminator (8 bytes)
//! [8..40]  - authority (32 bytes, Address)
//! [40..72] - mint (32 bytes, Address)
//! [72..80] - balance (8 bytes, u64)
//! [80]     - bump (1 byte, u8)

use pinocchio::Address;

/// Read the mint from pool account data
#[inline]
pub fn get_pool_mint(pool_data: &[u8]) -> Address {
    let mut mint_bytes = [0u8; 32];
    mint_bytes.copy_from_slice(&pool_data[40..72]);
    Address::from(mint_bytes)
}

/// Read the balance from pool account data
#[inline]
pub fn get_pool_balance(pool_data: &[u8]) -> u64 {
    u64::from_le_bytes(pool_data[72..80].try_into().unwrap())
}

/// Write the balance to pool account data
#[inline]
pub fn set_pool_balance(pool_data: &mut [u8], balance: u64) {
    pool_data[72..80].copy_from_slice(&balance.to_le_bytes());
}
