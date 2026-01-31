use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("CnchrGWaM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCL");

#[program]
pub mod account_data_matching_anchor {
    use super::*;

    pub fn initialize_pool(ctx: Context<InitializePool>) -> Result<()> {
        instructions::initialize_pool(ctx)
    }

    pub fn deposit_vulnerable(ctx: Context<DepositVulnerable>, amount: u64) -> Result<()> {
        instructions::vulnerable::deposit(ctx, amount)
    }

    pub fn deposit_secure(ctx: Context<DepositSecure>, amount: u64) -> Result<()> {
        instructions::secure::deposit(ctx, amount)
    }
}
