use anchor_lang::prelude::*;
use crate::errors::ErrorCode;

// ============================================================
// VULNERABLE: Type Cosplay
// ============================================================
// ISSUE: No discriminator verification - accepts any account type
// IMPACT: Attacker uses User account as Vault
// ============================================================

/// VULNERABLE: Uses AccountInfo - no type discrimination
#[derive(Accounts)]
pub struct WithdrawVulnerable<'info> {
    /// CHECK: Intentionally vulnerable - no type check
    #[account(mut)]
    pub vault: AccountInfo<'info>,
    pub authority: Signer<'info>,
}

pub fn withdraw(ctx: Context<WithdrawVulnerable>, amount: u64) -> Result<()> {
    let vault_info = &ctx.accounts.vault;
    let data = vault_info.try_borrow_data()?;
    
    // ⚠️ VULNERABLE: We read balance at offset without checking discriminator!
    // A User account has 'points' at the same offset as Vault.balance
    let balance = u64::from_le_bytes(data[40..48].try_into().unwrap());
    
    if balance < amount {
        return Err(ErrorCode::InsufficientFunds.into());
    }
    
    drop(data);
    let mut data = vault_info.try_borrow_mut_data()?;
    let new_balance = balance.checked_sub(amount).unwrap();
    data[40..48].copy_from_slice(&new_balance.to_le_bytes());
    
    msg!("VULNERABLE: Withdrew without type verification");
    Ok(())
}
