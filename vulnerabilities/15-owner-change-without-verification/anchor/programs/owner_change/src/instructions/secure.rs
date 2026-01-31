use anchor_lang::prelude::*;

use crate::errors::ErrorCode;

// ============================================================
// SECURE: Owner Change Without Verification - Fixed
// ============================================================
// FIX: Record owner before CPI, verify unchanged after.
// ============================================================

#[derive(Accounts)]
pub struct CpiSecure<'info> {
    /// CHECK: Owner verified before/after CPI
    #[account(mut)]
    pub mutable_account: AccountInfo<'info>,
    /// CHECK: CPI target (e.g. system program)
    pub cpi_target: AccountInfo<'info>,
}

pub fn cpi(ctx: Context<CpiSecure>) -> Result<()> {
    let acc = &ctx.accounts.mutable_account;
    let owner_before = *acc.owner;

    // Simulate CPI: in production, invoke(cpi_target, [mutable_account, ...]).
    let _ = &ctx.accounts.cpi_target;

    require!(acc.owner == &owner_before, ErrorCode::OwnerChanged);
    msg!("SECURE: CPI done, owner verified unchanged");
    Ok(())
}
