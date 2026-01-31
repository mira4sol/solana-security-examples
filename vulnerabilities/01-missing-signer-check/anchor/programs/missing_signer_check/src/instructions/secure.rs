use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::ErrorCode;

// ============================================================
// SECURE: Missing Signer Check - Fixed
// ============================================================
// 
// FIX: The account struct uses `Signer<'info>` instead of 
//      `AccountInfo<'info>`. Anchor automatically verifies
//      that this account has signed the transaction.
// 
// WHY: The Signer type is a compile-time guarantee that forces
//      signature verification. If the authority hasn't signed,
//      the transaction will fail before this code even runs.
// 
// ADDITIONAL: We also use `has_one = authority` constraint to
//             verify the signer matches the vault's authority.
// 
// ============================================================

/// ============================================================
/// SECURE: Withdraw accounts - WITH signer verification!
/// ============================================================
/// 
/// FIX: The authority field uses Signer<'info> type
/// Anchor automatically verifies the signature at runtime
/// 
/// WHY: The transaction will fail if authority hasn't signed,
/// preventing unauthorized withdrawals
/// 
/// ============================================================
#[derive(Accounts)]
pub struct WithdrawSecure<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.authority.as_ref()],
        bump = vault.bump,
        has_one = authority  // Also verify authority matches vault.authority
    )]
    pub vault: Account<'info, Vault>,
    
    // ✅ SECURE: Using Signer type enforces signature verification
    pub authority: Signer<'info>,
}

pub fn withdraw(ctx: Context<WithdrawSecure>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // ✅ SECURE: At this point, Anchor has ALREADY verified:
    // 1. The authority account has signed this transaction (Signer type)
    // 2. The authority matches vault.authority (has_one constraint)
    //
    // If either check failed, we would never reach this code!
    
    // Check sufficient balance
    if vault.balance < amount {
        return Err(ErrorCode::InsufficientFunds.into());
    }
    
    // Safe to deduct - authority is verified
    vault.balance = vault.balance.checked_sub(amount).ok_or(ErrorCode::Overflow)?;
    
    msg!("SECURE: Withdrew {} lamports", amount);
    msg!("Authority {} verified as signer", ctx.accounts.authority.key());
    
    Ok(())
}
