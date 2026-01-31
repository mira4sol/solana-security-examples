//! Vault layout: [0..8] discriminator, [8..40] authority, [40..48] balance.

#[inline]
pub fn set_authority(data: &mut [u8], auth: &[u8; 32]) {
    if data.len() >= 40 {
        data[8..40].copy_from_slice(auth);
    }
}

#[inline]
pub fn set_balance(data: &mut [u8], bal: u64) {
    if data.len() >= 48 {
        data[40..48].copy_from_slice(&bal.to_le_bytes());
    }
}
