use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("7UsH5wXosEGAaSS8HS7zKN3GttxVV2zJWB1vbQBTzpt");

#[program]
pub mod sysvar_validation_anchor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize(ctx)
    }

    pub fn use_clock_vulnerable(ctx: Context<UseClockVulnerable>) -> Result<()> {
        instructions::vulnerable::use_clock(ctx)
    }

    pub fn use_clock_secure(ctx: Context<UseClockSecure>) -> Result<()> {
        instructions::secure::use_clock(ctx)
    }
}
