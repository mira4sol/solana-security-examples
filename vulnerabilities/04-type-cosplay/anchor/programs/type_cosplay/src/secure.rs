use anchor_lang::prelude::*;
use crate::{WithdrawSecure, ErrorCode};

// ============================================================
// SECURE: Type Cosplay - Fixed
// ============================================================
// FIX: Account<Vault> type verifies discriminator automatically
// ============================================================

pub fn withdraw(ctx: Context<WithdrawSecure>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // ✅ SECURE: Anchor already verified this is a Vault (not User)
    // by checking the 8-byte discriminator
    
    if vault.balance < amount {
        return Err(ErrorCode::InsufficientFunds.into());
    }
    
    vault.balance = vault.balance.checked_sub(amount).unwrap();
    
    msg!("SECURE: Withdrew with verified account type");
    Ok(())
}
