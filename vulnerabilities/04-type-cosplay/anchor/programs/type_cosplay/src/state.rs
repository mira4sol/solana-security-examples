use anchor_lang::prelude::*;

/// Vault account. After the 8-byte discriminator:
/// authority (32) at offset 8, balance (8) at offset 40.
#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
    pub bump: u8,
}

/// User account. `points` is at the same offset as `Vault::balance`.
#[account]
#[derive(InitSpace)]
pub struct User {
    pub owner: Pubkey,
    pub points: u64,
    pub bump: u8,
}
