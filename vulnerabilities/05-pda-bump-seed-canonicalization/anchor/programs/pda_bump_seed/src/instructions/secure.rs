use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// SECURE: PDA Bump Seed Canonicalization - Fixed
// ============================================================
// FIX: Uses ctx.bumps to get canonical bump from Anchor
// WHY: Ensures only the canonical (highest) bump is used
// ============================================================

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

pub fn initialize(ctx: Context<InitializeSecure>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.authority = ctx.accounts.authority.key();
    vault.balance = 0;
    
    // ✅ SECURE: Uses canonical bump from Anchor's derivation
    // This is always the highest valid bump (first one found)
    vault.bump = ctx.bumps.vault;
    
    msg!("SECURE: Initialized with canonical bump: {}", vault.bump);
    Ok(())
}
