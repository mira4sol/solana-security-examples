use crate::state::SlotRecord;
use anchor_lang::prelude::*;

// ============================================================
// VULNERABLE: Sysvar Account Validation
// ============================================================
// ISSUE: Uses clock account without verifying it is the real Clock sysvar.
// IMPACT: Attacker passes fake clock with chosen slot (Wormhole-style).
// ============================================================

/// VULNERABLE: Accepts any account as clock - no address check.
#[derive(Accounts)]
pub struct UseClockVulnerable<'info> {
    #[account(
        mut,
        seeds = [b"slot_record"],
        bump
    )]
    pub record: Account<'info, SlotRecord>,

    /// CHECK: Intentionally vulnerable - no sysvar address verification.
    pub clock: AccountInfo<'info>,
}

pub fn use_clock(ctx: Context<UseClockVulnerable>) -> Result<()> {
    let clock = anchor_lang::solana_program::clock::Clock::from_account_info(&ctx.accounts.clock)?;
    let slot = clock.slot;

    let record = &mut ctx.accounts.record;
    record.last_slot = slot;

    msg!("VULNERABLE: Recorded slot {} from unverified clock", slot);
    Ok(())
}
