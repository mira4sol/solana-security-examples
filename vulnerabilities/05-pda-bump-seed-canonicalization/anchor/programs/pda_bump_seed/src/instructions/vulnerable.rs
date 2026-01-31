use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// VULNERABLE: PDA Bump Seed Canonicalization
// ============================================================
// ISSUE: Accepts user-provided bump without ensuring it's canonical
// IMPACT: Attacker can create alternative PDAs at non-canonical bumps
// ============================================================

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

pub fn initialize(ctx: Context<InitializeVulnerable>, bump: u8) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.authority = ctx.accounts.authority.key();
    vault.balance = 0;
    
    // ⚠️ VULNERABLE: Stores user-provided bump - may not be canonical!
    // Attacker can create multiple PDAs at different bump values
    vault.bump = bump;
    
    msg!("VULNERABLE: Initialized with user-provided bump: {}", bump);
    Ok(())
}
