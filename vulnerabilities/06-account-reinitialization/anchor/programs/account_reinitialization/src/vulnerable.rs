use anchor_lang::prelude::*;
use crate::InitializeVulnerable;

// VULNERABLE: No check for existing initialization
pub fn initialize(ctx: Context<InitializeVulnerable>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // Overwrites existing data without checking!
    vault.authority = ctx.accounts.authority.key();
    vault.balance = 0;
    vault.is_initialized = true;
    
    msg!("VULNERABLE: Initialized (or re-initialized!) vault");
    Ok(())
}
