use anchor_lang::prelude::*;

pub mod secure;
pub mod vulnerable;

pub use secure::*;
pub use vulnerable::*;

use crate::state::{User, Vault};

/// Create a vault and a user account for the same authority.
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,

    #[account(
        init,
        payer = payer,
        space = 8 + User::INIT_SPACE,
        seeds = [b"user", authority.key().as_ref()],
        bump
    )]
    pub user: Account<'info, User>,

    pub authority: Signer<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn initialize(
    ctx: Context<Initialize>,
    vault_balance: u64,
    user_points: u64,
) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.authority = ctx.accounts.authority.key();
    vault.balance = vault_balance;
    vault.bump = ctx.bumps.vault;

    let user = &mut ctx.accounts.user;
    user.owner = ctx.accounts.authority.key();
    user.points = user_points;
    user.bump = ctx.bumps.user;

    Ok(())
}
