use anchor_lang::prelude::*;

pub mod vulnerable;
pub mod secure;

declare_id!("CYPETo3zR37C1zSbBNjqsoLyruUKhckiGRkmyrGk1Js2");

#[program]
pub mod duplicate_mutable_accounts_anchor {
    use super::*;

    pub fn transfer_vulnerable(ctx: Context<TransferVulnerable>, amount: u64) -> Result<()> {
        vulnerable::transfer(ctx, amount)
    }

    pub fn transfer_secure(ctx: Context<TransferSecure>, amount: u64) -> Result<()> {
        secure::transfer(ctx, amount)
    }
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub balance: u64,
}

/// VULNERABLE: No check for duplicate accounts
#[derive(Accounts)]
pub struct TransferVulnerable<'info> {
    #[account(mut)]
    pub source: Account<'info, Vault>,
    #[account(mut)]
    pub destination: Account<'info, Vault>,
}

/// SECURE: Verifies accounts are different
#[derive(Accounts)]
pub struct TransferSecure<'info> {
    #[account(mut, constraint = source.key() != destination.key() @ ErrorCode::DuplicateAccount)]
    pub source: Account<'info, Vault>,
    #[account(mut)]
    pub destination: Account<'info, Vault>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Duplicate accounts not allowed")]
    DuplicateAccount,
}
