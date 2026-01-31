//! Account state for the Sysvar Account Validation example
//!
//! SlotRecord layout:
//! [0..8]   - discriminator
//! [8..16]  - last_slot (u64)

#[inline]
pub fn get_last_slot(data: &[u8]) -> u64 {
    u64::from_le_bytes(data[8..16].try_into().unwrap())
}

#[inline]
pub fn set_last_slot(data: &mut [u8], slot: u64) {
    data[8..16].copy_from_slice(&slot.to_le_bytes());
}
