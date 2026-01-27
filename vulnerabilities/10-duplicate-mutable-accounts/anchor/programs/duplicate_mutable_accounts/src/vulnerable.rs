use anchor_lang::prelude::*;
use crate::TransferVulnerable;

// VULNERABLE: Doesn't check for duplicate accounts
pub fn transfer(ctx: Context<TransferVulnerable>, amount: u64) -> Result<()> {
    let source = &mut ctx.accounts.source;
    let dest = &mut ctx.accounts.destination;
    
    // If source == destination, this is exploitable!
    source.balance -= amount;
    dest.balance += amount;
    
    msg!("VULNERABLE: Transfer without duplicate check");
    Ok(())
}
