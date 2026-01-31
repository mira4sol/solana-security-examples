use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// VULNERABLE: Account Reinitialization
// ============================================================
// ISSUE: No check for existing initialization
// IMPACT: Attacker can reinitialize to change authority
// ============================================================

/// VULNERABLE: Doesn't check if already initialized
#[derive(Accounts)]
pub struct InitializeVulnerable<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

pub fn initialize(ctx: Context<InitializeVulnerable>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // ⚠️ VULNERABLE: Overwrites existing data without checking!
    // An attacker can call this on an existing vault to
    // replace the authority with their own address
    vault.authority = ctx.accounts.authority.key();
    vault.balance = 0;
    vault.is_initialized = true;
    
    msg!("VULNERABLE: Initialized (or re-initialized!) vault");
    Ok(())
}
