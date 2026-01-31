use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::errors::ErrorCode;
use crate::state::MIN_BALANCE;

// ============================================================
// VULNERABLE: Account Reload After CPI
// ============================================================
// ISSUE: Uses in-memory balance after CPI without reload.
// IMPACT: Stale balance can pass "balance >= MIN" check when actual balance is too low.
// ============================================================

#[derive(Accounts)]
pub struct TransferAndCheck<'info> {
    #[account(mut)]
    pub from: Account<'info, TokenAccount>,
    #[account(mut)]
    pub to: Account<'info, TokenAccount>,
    pub authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

pub fn transfer_and_check(ctx: Context<TransferAndCheck>, amount: u64) -> Result<()> {
    let cpi_accounts = Transfer {
        from: ctx.accounts.from.to_account_info(),
        to: ctx.accounts.to.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
    };
    let cpi_ctx =
        CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::transfer(cpi_ctx, amount)?;

    // VULNERABLE: Check balance WITHOUT reload. We still have stale in-memory data.
    require!(
        ctx.accounts.from.amount >= MIN_BALANCE,
        ErrorCode::BalanceTooLow
    );
    msg!("VULNERABLE: Check passed with stale balance");
    Ok(())
}
