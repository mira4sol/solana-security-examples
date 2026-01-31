use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("BPzFdiDRCo6hKZDKBF32hbDjb7DV4toubnqUkVFnQCcZ");

#[program]
pub mod reload_after_cpi_anchor {
    use super::*;

    pub fn transfer_and_check_vulnerable(
        ctx: Context<TransferAndCheck>,
        amount: u64,
    ) -> Result<()> {
        instructions::vulnerable::transfer_and_check(ctx, amount)
    }

    pub fn transfer_and_check_secure(ctx: Context<TransferAndCheck>, amount: u64) -> Result<()> {
        instructions::secure::transfer_and_check(ctx, amount)
    }
}
