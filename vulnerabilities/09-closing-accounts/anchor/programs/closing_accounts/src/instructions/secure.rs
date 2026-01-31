use anchor_lang::prelude::*;
use crate::state::Vault;

// ============================================================
// SECURE: Closing Accounts - Fixed
// ============================================================
// FIX: Uses close constraint which zeros data
// WHY: Zeroed discriminator prevents account from being used after close
// ============================================================

/// SECURE: Uses close constraint
#[derive(Accounts)]
pub struct CloseSecure<'info> {
    #[account(mut, has_one = authority, close = destination)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    /// CHECK: Destination for lamports
    #[account(mut)]
    pub destination: AccountInfo<'info>,
}

pub fn close(_ctx: Context<CloseSecure>) -> Result<()> {
    // ✅ SECURE: Anchor's close constraint handles everything:
    // 1. Transfers all lamports to destination
    // 2. Zeros all account data (including discriminator)
    // 3. Assigns account to System Program
    //
    // Even if attacker refunds lamports, the account can't be used
    // because the discriminator is zeroed!
    
    msg!("SECURE: Closed with data zeroed");
    Ok(())
}
