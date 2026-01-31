use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("AnchrGW8M9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCJ");

#[program]
pub mod missing_signer_check_anchor {
    use super::*;

    /// Initialize a new vault
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize(ctx)
    }

    /// Deposit funds into the vault
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit(ctx, amount)
    }

    /// VULNERABLE: Withdraw without proper signer verification
    pub fn withdraw_vulnerable(ctx: Context<WithdrawVulnerable>, amount: u64) -> Result<()> {
        instructions::vulnerable::withdraw(ctx, amount)
    }

    /// SECURE: Withdraw with proper signer verification
    pub fn withdraw_secure(ctx: Context<WithdrawSecure>, amount: u64) -> Result<()> {
        instructions::secure::withdraw(ctx, amount)
    }
}
