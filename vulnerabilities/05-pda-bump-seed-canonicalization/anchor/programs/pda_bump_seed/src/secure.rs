use anchor_lang::prelude::*;
use crate::InitializeSecure;

// ============================================================
// SECURE: PDA Bump Seed Canonicalization - Fixed
// ============================================================
// FIX: Uses ctx.bumps to get canonical bump from Anchor
// WHY: Ensures only the canonical (highest) bump is used
// ============================================================

pub fn initialize(ctx: Context<InitializeSecure>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.authority = ctx.accounts.authority.key();
    vault.balance = 0;
    
    // Uses canonical bump from Anchor's derivation
    vault.bump = ctx.bumps.vault;
    
    msg!("SECURE: Initialized with canonical bump: {}", vault.bump);
    Ok(())
}
