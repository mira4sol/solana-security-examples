use anchor_lang::prelude::*;

pub mod vulnerable;
pub mod secure;

declare_id!("DnchrGWbM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCM");

#[program]
pub mod type_cosplay_anchor {
    use super::*;

    pub fn withdraw_vulnerable(ctx: Context<WithdrawVulnerable>, amount: u64) -> Result<()> {
        vulnerable::withdraw(ctx, amount)
    }

    pub fn withdraw_secure(ctx: Context<WithdrawSecure>, amount: u64) -> Result<()> {
        secure::withdraw(ctx, amount)
    }
}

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

/// VULNERABLE: Uses AccountInfo - no type discrimination
#[derive(Accounts)]
pub struct WithdrawVulnerable<'info> {
    /// CHECK: Intentionally vulnerable - no type check
    #[account(mut)]
    pub vault: AccountInfo<'info>,
    pub authority: Signer<'info>,
}

/// SECURE: Uses Account<Vault> - automatic type discrimination
#[derive(Accounts)]
pub struct WithdrawSecure<'info> {
    #[account(mut, has_one = authority)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid account type")]
    InvalidAccountType,
    #[msg("Insufficient funds")]
    InsufficientFunds,
}
