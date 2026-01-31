use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;

declare_id!("GnchrGWeM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCQ");

#[program]
pub mod arbitrary_cpi_anchor {
    use super::*;

    pub fn transfer_vulnerable(ctx: Context<TransferVulnerable>, amount: u64) -> Result<()> {
        instructions::vulnerable::transfer(ctx, amount)
    }

    pub fn transfer_secure(ctx: Context<TransferSecure>, amount: u64) -> Result<()> {
        instructions::secure::transfer(ctx, amount)
    }
}
