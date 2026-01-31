use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::ErrorCode;

// ============================================================
// SECURE: Type Cosplay - Fixed
// ============================================================
// FIX: Account<Vault> type verifies discriminator automatically
// ============================================================

/// SECURE: Uses Account<Vault> - automatic type discrimination
#[derive(Accounts)]
pub struct WithdrawSecure<'info> {
    #[account(mut, has_one = authority)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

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
