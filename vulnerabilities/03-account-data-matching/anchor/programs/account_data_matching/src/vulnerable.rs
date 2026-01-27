use anchor_lang::prelude::*;
use crate::{DepositVulnerable, ErrorCode};

// ============================================================
// VULNERABLE: Account Data Matching
// ============================================================
// 
// ISSUE: This function accepts a token account without verifying
//        that its mint matches the pool's expected mint.
// 
// IMPACT: Attacker can deposit tokens from a different mint,
//         contaminating the pool or stealing from wrong pools.
// 
// ============================================================

pub fn deposit(ctx: Context<DepositVulnerable>, amount: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    
    // ⚠️ VULNERABLE: We accept the token account without verifying
    // that its mint matches pool.mint!
    //
    // An attacker could pass a token account for MINT_B when
    // the pool expects MINT_A, causing accounting issues.
    
    // Just update the pool balance without proper verification
    pool.balance = pool.balance.checked_add(amount).ok_or(ErrorCode::Overflow)?;
    
    msg!("VULNERABLE: Deposited {} without verifying mint", amount);
    
    Ok(())
}
