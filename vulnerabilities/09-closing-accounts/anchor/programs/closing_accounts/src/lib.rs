use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("F4P2d3zzXgSqKqJLac5F2LpkBzLe3QCzmM1m3ERgyc8n");

#[program]
pub mod closing_accounts_anchor {
    use super::*;

    pub fn close_vulnerable(ctx: Context<CloseVulnerable>) -> Result<()> {
        instructions::vulnerable::close(ctx)
    }

    pub fn close_secure(ctx: Context<CloseSecure>) -> Result<()> {
        instructions::secure::close(ctx)
    }
}
