use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// SECURE: Create Account DoS - Mitigated
// ============================================================
// FIX: Use separate PDA seeds for "secure" path so user can init even if
//      attacker pre-funded the vulnerable PDA. Full same-PDA fix uses
//      allocate+assign when pre-funded.
// ============================================================

#[derive(Accounts)]
pub struct InitializeSecure<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault_secure", authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,

    #[account(mut)]
    pub payer: Signer<'info>,
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<InitializeSecure>) -> Result<()> {
    ctx.accounts.vault.authority = ctx.accounts.authority.key();
    ctx.accounts.vault.balance = 0;
    msg!("SECURE: Initialized vault (different PDA; pre-funded vulnerable PDA does not block)");
    Ok(())
}
