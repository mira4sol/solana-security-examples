use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Game {
    pub authority: Pubkey,
    pub last_random: u64,
}
