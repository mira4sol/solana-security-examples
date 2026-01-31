use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// VULNERABLE: Duplicate Mutable Accounts
// ============================================================
// ISSUE: Doesn't check for duplicate accounts
// IMPACT: Attacker can double-spend or manipulate balances
// ============================================================

/// VULNERABLE: No check for duplicate accounts
#[derive(Accounts)]
pub struct TransferVulnerable<'info> {
    #[account(mut)]
    pub source: Account<'info, Vault>,
    #[account(mut)]
    pub destination: Account<'info, Vault>,
}

pub fn transfer(ctx: Context<TransferVulnerable>, amount: u64) -> Result<()> {
    let source = &mut ctx.accounts.source;
    let dest = &mut ctx.accounts.destination;
    
    // ⚠️ VULNERABLE: If source == destination (same account passed twice)
    // Anchor creates separate RefMut references but both point to same data
    // The final state depends on write order - usually the last write wins
    //
    // Example: balance=100, transfer 50
    // source.balance = 100 - 50 = 50
    // dest.balance = 100 + 50 = 150 (reads stale value!)
    // Final balance: 150 (user gained 50 out of thin air!)
    source.balance -= amount;
    dest.balance += amount;
    
    msg!("VULNERABLE: Transfer without duplicate check");
    Ok(())
}
