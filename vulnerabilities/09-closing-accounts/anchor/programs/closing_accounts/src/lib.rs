use anchor_lang::prelude::*;

pub mod secure;
pub mod vulnerable;

declare_id!("F4P2d3zzXgSqKqJLac5F2LpkBzLe3QCzmM1m3ERgyc8n");

#[program]
pub mod closing_accounts_anchor {
    use super::*;

    pub fn close_vulnerable(ctx: Context<CloseVulnerable>) -> Result<()> {
        vulnerable::close(ctx)
    }

    pub fn close_secure(ctx: Context<CloseSecure>) -> Result<()> {
        secure::close(ctx)
    }
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

/// VULNERABLE: Doesn't zero data on close
#[derive(Accounts)]
pub struct CloseVulnerable<'info> {
    #[account(mut, has_one = authority)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    /// CHECK: Destination for lamports
    #[account(mut)]
    pub destination: AccountInfo<'info>,
}

/// SECURE: Uses close constraint
#[derive(Accounts)]
pub struct CloseSecure<'info> {
    #[account(mut, has_one = authority, close = destination)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    /// CHECK: Destination for lamports
    #[account(mut)]
    pub destination: AccountInfo<'info>,
}
