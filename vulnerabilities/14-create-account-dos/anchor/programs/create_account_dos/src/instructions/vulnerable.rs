use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// VULNERABLE: Create Account DoS
// ============================================================
// ISSUE: Standard init; if attacker pre-funds PDA with 1 lamport, create_account fails.
// IMPACT: User cannot initialize; DoS.
// ============================================================

#[derive(Accounts)]
pub struct InitializeVulnerable<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,

    #[account(mut)]
    pub payer: Signer<'info>,
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<InitializeVulnerable>) -> Result<()> {
    ctx.accounts.vault.authority = ctx.accounts.authority.key();
    ctx.accounts.vault.balance = 0;
    msg!("VULNERABLE: Initialized vault (fails if PDA pre-funded)");
    Ok(())
}
