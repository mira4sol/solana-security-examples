//! Account state definitions for the Insecure Randomness example
//!
//! Game Account Layout:
//! [0..32]  - player (32 bytes, Address)
//! [32..40] - random_value (8 bytes, u64)

/// Read the random value from game account data
#[inline]
pub fn get_random_value(game_data: &[u8]) -> u64 {
    u64::from_le_bytes(game_data[32..40].try_into().unwrap())
}

/// Write the random value to game account data
#[inline]
pub fn set_random_value(game_data: &mut [u8], value: u64) {
    game_data[32..40].copy_from_slice(&value.to_le_bytes());
}
