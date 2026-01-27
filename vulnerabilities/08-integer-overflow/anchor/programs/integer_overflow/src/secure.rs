use anchor_lang::prelude::*;
use crate::{Withdraw, ErrorCode};

// SECURE: Uses checked arithmetic
pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // Safe: checked_sub returns None on underflow
    vault.balance = vault.balance
        .checked_sub(amount)
        .ok_or(ErrorCode::Overflow)?;
    
    msg!("SECURE: Withdrew {} (checked)", amount);
    Ok(())
}
