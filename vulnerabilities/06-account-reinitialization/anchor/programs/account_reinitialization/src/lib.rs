use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("FnchrGWdM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCP");

#[program]
pub mod account_reinitialization_anchor {
    use super::*;

    pub fn initialize_vulnerable(ctx: Context<InitializeVulnerable>) -> Result<()> {
        instructions::vulnerable::initialize(ctx)
    }

    pub fn initialize_secure(ctx: Context<InitializeSecure>) -> Result<()> {
        instructions::secure::initialize(ctx)
    }
}
