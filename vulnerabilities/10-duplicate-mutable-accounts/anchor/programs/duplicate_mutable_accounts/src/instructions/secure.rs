use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::ErrorCode;

// ============================================================
// SECURE: Duplicate Mutable Accounts - Fixed
// ============================================================
// FIX: Constraint verifies accounts are different
// WHY: Prevents passing same account for source and destination
// ============================================================

/// SECURE: Verifies accounts are different
#[derive(Accounts)]
pub struct TransferSecure<'info> {
    #[account(mut, constraint = source.key() != destination.key() @ ErrorCode::DuplicateAccount)]
    pub source: Account<'info, Vault>,
    #[account(mut)]
    pub destination: Account<'info, Vault>,
}

pub fn transfer(ctx: Context<TransferSecure>, amount: u64) -> Result<()> {
    let source = &mut ctx.accounts.source;
    let dest = &mut ctx.accounts.destination;
    
    // ✅ SECURE: Anchor verified source.key() != destination.key()
    // If someone passes the same account twice, transaction fails
    // with DuplicateAccount error before reaching this code
    source.balance -= amount;
    dest.balance += amount;
    
    msg!("SECURE: Transfer with duplicate check");
    Ok(())
}
