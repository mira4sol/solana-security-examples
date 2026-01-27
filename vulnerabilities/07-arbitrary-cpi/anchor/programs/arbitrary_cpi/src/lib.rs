use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};

pub mod secure;
pub mod vulnerable;

declare_id!("GnchrGWeM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCQ");

#[program]
pub mod arbitrary_cpi_anchor {
    use super::*;

    pub fn transfer_vulnerable(ctx: Context<TransferVulnerable>, amount: u64) -> Result<()> {
        vulnerable::transfer(ctx, amount)
    }

    pub fn transfer_secure(ctx: Context<TransferSecure>, amount: u64) -> Result<()> {
        secure::transfer(ctx, amount)
    }
}

/// VULNERABLE: Accepts any program for token transfer
#[derive(Accounts)]
pub struct TransferVulnerable<'info> {
    #[account(mut)]
    pub from: Account<'info, TokenAccount>,
    #[account(mut)]
    pub to: Account<'info, TokenAccount>,
    pub authority: Signer<'info>,
    /// CHECK: Intentionally vulnerable - accepts any program
    pub token_program: AccountInfo<'info>,
}

/// SECURE: Validates token program ID
#[derive(Accounts)]
pub struct TransferSecure<'info> {
    #[account(mut)]
    pub from: Account<'info, TokenAccount>,
    #[account(mut)]
    pub to: Account<'info, TokenAccount>,
    pub authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid program for CPI")]
    InvalidProgram,
}
