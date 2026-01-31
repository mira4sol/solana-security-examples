use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// SECURE: Account Reinitialization - Fixed
// ============================================================
// FIX: Uses init constraint - only works on fresh accounts
// WHY: Anchor's init constraint ensures discriminator is zeroed
// ============================================================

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

pub fn initialize(ctx: Context<InitializeSecure>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // ✅ SECURE: Anchor's init constraint ensures account is new
    // If the account already has a discriminator, init fails
    vault.authority = ctx.accounts.authority.key();
    vault.balance = 0;
    vault.is_initialized = true;
    
    msg!("SECURE: Initialized new vault");
    Ok(())
}
