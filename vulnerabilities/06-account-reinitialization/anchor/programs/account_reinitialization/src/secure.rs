use anchor_lang::prelude::*;
use crate::InitializeSecure;

// SECURE: Uses init constraint - only works on fresh accounts
pub fn initialize(ctx: Context<InitializeSecure>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // Safe - Anchor's init constraint ensures account is new
    vault.authority = ctx.accounts.authority.key();
    vault.balance = 0;
    vault.is_initialized = true;
    
    msg!("SECURE: Initialized new vault");
    Ok(())
}
