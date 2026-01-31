use anchor_lang::prelude::*;
use crate::instructions::Withdraw;
use crate::errors::ErrorCode;

// ============================================================
// SECURE: Integer Overflow/Underflow - Fixed
// ============================================================
// FIX: Uses checked arithmetic operations
// WHY: checked_sub returns None on underflow instead of wrapping
// ============================================================

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // ✅ SECURE: checked_sub returns None on underflow
    // The ok_or converts None to an error, preventing the attack
    vault.balance = vault.balance
        .checked_sub(amount)
        .ok_or(ErrorCode::Overflow)?;
    
    msg!("SECURE: Withdrew {} (checked)", amount);
    Ok(())
}
