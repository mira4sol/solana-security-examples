use anchor_lang::prelude::*;

pub mod vulnerable;
pub mod secure;

declare_id!("CnchrGWaM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCL");

#[program]
pub mod account_data_matching_anchor {
    use super::*;

    pub fn initialize_pool(ctx: Context<InitializePool>) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.authority = ctx.accounts.authority.key();
        pool.mint = ctx.accounts.mint.key();
        pool.balance = 0;
        pool.bump = ctx.bumps.pool;
        Ok(())
    }

    pub fn deposit_vulnerable(ctx: Context<DepositVulnerable>, amount: u64) -> Result<()> {
        vulnerable::deposit(ctx, amount)
    }

    pub fn deposit_secure(ctx: Context<DepositSecure>, amount: u64) -> Result<()> {
        secure::deposit(ctx, amount)
    }
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub authority: Pubkey,
    pub mint: Pubkey,
    pub balance: u64,
    pub bump: u8,
}

#[derive(Accounts)]
pub struct InitializePool<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    /// CHECK: Mint for this pool
    pub mint: AccountInfo<'info>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// VULNERABLE: No verification that token account matches pool's mint
#[derive(Accounts)]
pub struct DepositVulnerable<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    /// CHECK: Intentionally vulnerable - no mint verification
    pub user_token_account: AccountInfo<'info>,
    pub user: Signer<'info>,
}

/// SECURE: Verifies token account's mint matches pool's mint
#[derive(Accounts)]
pub struct DepositSecure<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(
        constraint = user_token_account.mint == pool.mint @ ErrorCode::MintMismatch,
        constraint = user_token_account.owner == user.key() @ ErrorCode::OwnerMismatch
    )]
    pub user_token_account: Account<'info, anchor_spl::token::TokenAccount>,
    pub user: Signer<'info>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Token account mint does not match pool mint")]
    MintMismatch,
    #[msg("Token account owner does not match user")]
    OwnerMismatch,
    #[msg("Arithmetic overflow")]
    Overflow,
}
