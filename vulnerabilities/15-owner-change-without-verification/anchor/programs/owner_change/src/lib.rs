use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("7nkdBMrKSfAxtsTwh2k9TkniadZSfwYbh3LtAZ9NtsvH");

#[program]
pub mod owner_change_anchor {
    use super::*;

    pub fn cpi_vulnerable(ctx: Context<CpiVulnerable>) -> Result<()> {
        instructions::vulnerable::cpi(ctx)
    }

    pub fn cpi_secure(ctx: Context<CpiSecure>) -> Result<()> {
        instructions::secure::cpi(ctx)
    }
}
