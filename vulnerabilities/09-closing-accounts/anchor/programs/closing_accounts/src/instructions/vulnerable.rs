use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// VULNERABLE: Closing Accounts
// ============================================================
// ISSUE: Doesn't zero account data on close
// IMPACT: Account can be "revived" by refunding lamports, retaining old data
// ============================================================

/// VULNERABLE: Doesn't zero data on close
#[derive(Accounts)]
pub struct CloseVulnerable<'info> {
    #[account(mut, has_one = authority)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    /// CHECK: Destination for lamports
    #[account(mut)]
    pub destination: AccountInfo<'info>,
}

pub fn close(ctx: Context<CloseVulnerable>) -> Result<()> {
    let vault = &ctx.accounts.vault;
    let dest = &ctx.accounts.destination;
    
    // ⚠️ VULNERABLE: Transfer lamports but DON'T zero data!
    // The account data remains intact even after lamports are removed
    **dest.to_account_info().try_borrow_mut_lamports()? += vault.to_account_info().lamports();
    **vault.to_account_info().try_borrow_mut_lamports()? = 0;
    
    // An attacker can:
    // 1. Call close to get lamports
    // 2. In same transaction, refund lamports to revive account
    // 3. Account still has old discriminator and data!
    msg!("VULNERABLE: Closed without zeroing data");
    Ok(())
}
