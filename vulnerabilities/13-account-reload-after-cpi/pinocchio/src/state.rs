//! State helpers for Account Reload After CPI
//! Token-account-like layout: amount at offset 64 (u64).

#[inline]
pub fn get_amount(data: &[u8]) -> u64 {
    if data.len() < 72 {
        return 0;
    }
    u64::from_le_bytes(data[64..72].try_into().unwrap())
}
