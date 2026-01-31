use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("EnchrGWcM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCN");

#[program]
pub mod pda_bump_seed_anchor {
    use super::*;

    pub fn initialize_vulnerable(ctx: Context<InitializeVulnerable>, bump: u8) -> Result<()> {
        instructions::vulnerable::initialize(ctx, bump)
    }

    pub fn initialize_secure(ctx: Context<InitializeSecure>) -> Result<()> {
        instructions::secure::initialize(ctx)
    }
}
