use anchor_lang::prelude::*;
use crate::{DepositSecure, ErrorCode};

// ============================================================
// SECURE: Account Data Matching - Fixed
// ============================================================
// 
// FIX: The accounts struct uses constraints to verify:
//      1. Token account's mint matches pool's mint
//      2. Token account's owner matches the user
// 
// WHY: Ensures only correct token accounts can be used,
//      preventing cross-mint contamination attacks.
// 
// ============================================================

pub fn deposit(ctx: Context<DepositSecure>, amount: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    
    // ✅ SECURE: At this point, Anchor has verified:
    // 1. user_token_account.mint == pool.mint (constraint)
    // 2. user_token_account.owner == user.key() (constraint)
    //
    // Wrong mint token accounts are rejected!
    
    pool.balance = pool.balance.checked_add(amount).ok_or(ErrorCode::Overflow)?;
    
    msg!("SECURE: Deposited {} with verified mint", amount);
    
    Ok(())
}
