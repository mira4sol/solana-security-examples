use crate::state::SlotRecord;
use anchor_lang::prelude::*;

// ============================================================
// SECURE: Sysvar Account Validation - Fixed
// ============================================================
// FIX: Enforce clock account address == sysvar::clock::ID.
// WHY: Prevents fake sysvar accounts (Wormhole $325M).
// ============================================================

/// SECURE: Clock must be the real Clock sysvar.
#[derive(Accounts)]
pub struct UseClockSecure<'info> {
    #[account(
        mut,
        seeds = [b"slot_record"],
        bump
    )]
    pub record: Account<'info, SlotRecord>,

    /// CHECK: Verified via address constraint below.
    #[account(address = anchor_lang::solana_program::sysvar::clock::ID)]
    pub clock: AccountInfo<'info>,
}

pub fn use_clock(ctx: Context<UseClockSecure>) -> Result<()> {
    let clock = anchor_lang::solana_program::clock::Clock::from_account_info(&ctx.accounts.clock)?;
    let slot = clock.slot;

    let record = &mut ctx.accounts.record;
    record.last_slot = slot;

    msg!("SECURE: Recorded slot {} from verified Clock sysvar", slot);
    Ok(())
}
