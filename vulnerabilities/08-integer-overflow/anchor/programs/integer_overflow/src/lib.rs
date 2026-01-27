use anchor_lang::prelude::*;

pub mod vulnerable;
pub mod secure;

declare_id!("HnchrGWfM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCR");

#[program]
pub mod integer_overflow_anchor {
    use super::*;

    pub fn withdraw_vulnerable(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        vulnerable::withdraw(ctx, amount)
    }

    pub fn withdraw_secure(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        secure::withdraw(ctx, amount)
    }
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = authority)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Insufficient funds")]
    InsufficientFunds,
}
