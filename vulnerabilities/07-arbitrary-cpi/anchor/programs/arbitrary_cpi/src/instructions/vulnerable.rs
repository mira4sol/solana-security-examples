use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_spl::token::TokenAccount;

// ============================================================
// VULNERABLE: Arbitrary CPI
// ============================================================
// ISSUE: Doesn't verify CPI target program
// IMPACT: Attacker can pass a malicious program that steals funds
// ============================================================

/// VULNERABLE: Accepts any program for token transfer
#[derive(Accounts)]
pub struct TransferVulnerable<'info> {
    #[account(mut)]
    pub from: Account<'info, TokenAccount>,
    #[account(mut)]
    pub to: Account<'info, TokenAccount>,
    pub authority: Signer<'info>,
    /// CHECK: Intentionally vulnerable - accepts any program
    pub token_program: AccountInfo<'info>,
}

pub fn transfer(ctx: Context<TransferVulnerable>, amount: u64) -> Result<()> {
    // ⚠️ VULNERABLE: Calls user-provided program without verification!
    // An attacker could pass a malicious program that:
    // - Ignores the transfer and does something else
    // - Transfers to a different account
    // - Steals tokens
    let ix = spl_token::instruction::transfer(
        ctx.accounts.token_program.key,
        &ctx.accounts.from.key(),
        &ctx.accounts.to.key(),
        &ctx.accounts.authority.key(),
        &[],
        amount,
    )?;
    
    invoke(
        &ix,
        &[
            ctx.accounts.from.to_account_info(),
            ctx.accounts.to.to_account_info(),
            ctx.accounts.authority.to_account_info(),
        ],
    )?;
    
    msg!("VULNERABLE: CPI to unverified program");
    Ok(())
}
