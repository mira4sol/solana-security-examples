use anchor_lang::prelude::*;

pub mod vulnerable;
pub mod secure;

declare_id!("EnchrGWcM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCN");

#[program]
pub mod pda_bump_seed_anchor {
    use super::*;

    pub fn initialize_vulnerable(ctx: Context<InitializeVulnerable>, bump: u8) -> Result<()> {
        vulnerable::initialize(ctx, bump)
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
    pub bump: u8,
}

/// VULNERABLE: Accepts user-provided bump without verification
#[derive(Accounts)]
#[instruction(bump: u8)]
pub struct InitializeVulnerable<'info> {
    // Uses user-provided bump - vulnerable!
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", authority.key().as_ref()],
        bump  // Accepts any valid bump
    )]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// SECURE: Uses canonical bump (find_program_address returns highest)
#[derive(Accounts)]
pub struct InitializeSecure<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", authority.key().as_ref()],
        bump  // Anchor uses canonical bump automatically
    )]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid bump seed")]
    InvalidBump,
}
