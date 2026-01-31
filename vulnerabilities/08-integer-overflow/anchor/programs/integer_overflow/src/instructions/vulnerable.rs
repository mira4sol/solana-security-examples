use anchor_lang::prelude::*;
use crate::instructions::Withdraw;

// ============================================================
// VULNERABLE: Integer Overflow/Underflow
// ============================================================
// ISSUE: Uses unchecked arithmetic operations
// IMPACT: Underflow wraps to huge value, allowing unlimited withdraw
// ============================================================

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // ⚠️ VULNERABLE: Unchecked subtraction can underflow!
    // If amount > balance, this wraps to a huge number (u64::MAX - diff)
    // Example: 100 - 150 = 18446744073709551566 (not -50!)
    vault.balance = vault.balance - amount;  // BAD!
    
    msg!("VULNERABLE: Withdrew {} (unchecked)", amount);
    Ok(())
}
