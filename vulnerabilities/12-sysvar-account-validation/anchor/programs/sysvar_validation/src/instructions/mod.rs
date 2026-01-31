use anchor_lang::prelude::*;

pub mod secure;
pub mod vulnerable;

pub use secure::*;
pub use vulnerable::*;

use crate::state::SlotRecord;

/// Initialize the global slot record (PDA).
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + SlotRecord::INIT_SPACE,
        seeds = [b"slot_record"],
        bump
    )]
    pub record: Account<'info, SlotRecord>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    ctx.accounts.record.last_slot = 0;
    Ok(())
}
