use anchor_lang::prelude::*;
use crate::InitializeVulnerable;

// ============================================================
// VULNERABLE: PDA Bump Seed Canonicalization
// ============================================================
// ISSUE: Accepts user-provided bump without ensuring it's canonical
// IMPACT: Attacker can create alternative PDAs at non-canonical bumps
// ============================================================

pub fn initialize(ctx: Context<InitializeVulnerable>, bump: u8) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.authority = ctx.accounts.authority.key();
    vault.balance = 0;
    
    // Stores user-provided bump - may not be canonical!
    vault.bump = bump;
    
    msg!("VULNERABLE: Initialized with user-provided bump: {}", bump);
    Ok(())
}
