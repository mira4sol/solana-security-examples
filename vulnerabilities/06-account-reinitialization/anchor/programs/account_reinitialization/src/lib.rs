use anchor_lang::prelude::*;

pub mod vulnerable;
pub mod secure;

declare_id!("FnchrGWdM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCP");

#[program]
pub mod account_reinitialization_anchor {
    use super::*;

    pub fn initialize_vulnerable(ctx: Context<InitializeVulnerable>) -> Result<()> {
        vulnerable::initialize(ctx)
    }

    pub fn initialize_secure(ctx: Context<InitializeSecure>) -> Result<()> {
        secure::initialize(ctx)
    }
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
    pub is_initialized: bool,
}

/// VULNERABLE: Doesn't check if already initialized
#[derive(Accounts)]
pub struct InitializeVulnerable<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

/// SECURE: Uses init constraint (only works on fresh accounts)
#[derive(Accounts)]
pub struct InitializeSecure<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Account already initialized")]
    AlreadyInitialized,
}
