use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct SlotRecord {
    pub last_slot: u64,
}
