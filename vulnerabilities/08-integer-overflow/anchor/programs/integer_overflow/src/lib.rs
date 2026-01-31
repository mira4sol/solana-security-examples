use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("HnchrGWfM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCR");

#[program]
pub mod integer_overflow_anchor {
    use super::*;

    pub fn withdraw_vulnerable(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::vulnerable::withdraw(ctx, amount)
    }

    pub fn withdraw_secure(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::secure::withdraw(ctx, amount)
    }
}
