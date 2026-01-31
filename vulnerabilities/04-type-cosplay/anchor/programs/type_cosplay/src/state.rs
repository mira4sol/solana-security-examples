use anchor_lang::prelude::*;

// Two account types with similar layout at certain offsets
#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

#[account]
#[derive(InitSpace)]
pub struct User {
    pub owner: Pubkey,
    pub points: u64, // Same offset as Vault.balance!
}
