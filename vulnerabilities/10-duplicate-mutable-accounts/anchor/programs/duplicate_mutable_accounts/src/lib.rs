use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("CYPETo3zR37C1zSbBNjqsoLyruUKhckiGRkmyrGk1Js2");

#[program]
pub mod duplicate_mutable_accounts_anchor {
    use super::*;

    pub fn transfer_vulnerable(ctx: Context<TransferVulnerable>, amount: u64) -> Result<()> {
        instructions::vulnerable::transfer(ctx, amount)
    }

    pub fn transfer_secure(ctx: Context<TransferSecure>, amount: u64) -> Result<()> {
        instructions::secure::transfer(ctx, amount)
    }
}
