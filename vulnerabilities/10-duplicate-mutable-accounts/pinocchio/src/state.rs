//! Account state definitions for the Duplicate Mutable Accounts example
//!
//! Account Layout (simple balance):
//! [0..8] - balance (8 bytes, u64)

/// Read the balance from account data
#[inline]
pub fn get_balance(data: &[u8]) -> u64 {
    u64::from_le_bytes(data[0..8].try_into().unwrap())
}

/// Write the balance to account data
#[inline]
pub fn set_balance(data: &mut [u8], balance: u64) {
    data[0..8].copy_from_slice(&balance.to_le_bytes());
}
