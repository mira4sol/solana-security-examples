use anchor_lang::prelude::*;
use crate::TransferSecure;

// SECURE: Constraint verifies accounts are different
pub fn transfer(ctx: Context<TransferSecure>, amount: u64) -> Result<()> {
    let source = &mut ctx.accounts.source;
    let dest = &mut ctx.accounts.destination;
    
    // Safe - Anchor verified source != destination
    source.balance -= amount;
    dest.balance += amount;
    
    msg!("SECURE: Transfer with duplicate check");
    Ok(())
}
