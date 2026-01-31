use anchor_lang::prelude::*;

/// Vault account that stores funds
#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
    pub bump: u8,
}
