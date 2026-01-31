use anchor_lang::prelude::*;

/// Vault account that stores funds
#[account]
#[derive(InitSpace)]
pub struct Vault {
    /// The authority that can withdraw funds
    pub authority: Pubkey,
    /// Current balance in lamports
    pub balance: u64,
    /// PDA bump seed
    pub bump: u8,
}
