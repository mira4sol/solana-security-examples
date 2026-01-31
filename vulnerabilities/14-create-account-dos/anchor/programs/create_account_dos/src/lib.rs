use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("HRa2EDU4k4YEw8H9h6fCjrVU51cFsoMcxoiocAqKmKDe");

#[program]
pub mod create_account_dos_anchor {
    use super::*;

    pub fn initialize_vulnerable(ctx: Context<InitializeVulnerable>) -> Result<()> {
        instructions::vulnerable::initialize(ctx)
    }

    pub fn initialize_secure(ctx: Context<InitializeSecure>) -> Result<()> {
        instructions::secure::initialize(ctx)
    }
}
