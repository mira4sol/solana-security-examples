use anchor_lang::prelude::*;
use crate::Withdraw;

// VULNERABLE: Uses unchecked arithmetic
pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // DANGER: Unchecked subtraction can underflow!
    // If amount > balance, this wraps to a huge number
    vault.balance = vault.balance - amount;  // BAD!
    
    msg!("VULNERABLE: Withdrew {} (unchecked)", amount);
    Ok(())
}
