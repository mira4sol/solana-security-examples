use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("DnchrGWbM9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCM");

#[program]
pub mod type_cosplay_anchor {
    use super::*;

    pub fn withdraw_vulnerable(ctx: Context<WithdrawVulnerable>, amount: u64) -> Result<()> {
        instructions::vulnerable::withdraw(ctx, amount)
    }

    pub fn withdraw_secure(ctx: Context<WithdrawSecure>, amount: u64) -> Result<()> {
        instructions::secure::withdraw(ctx, amount)
    }
}
