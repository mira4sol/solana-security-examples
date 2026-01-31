use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::errors::ErrorCode;
use crate::instructions::TransferAndCheck;
use crate::state::MIN_BALANCE;

// ============================================================
// SECURE: Account Reload After CPI - Fixed
// ============================================================
// FIX: Reload token account after CPI, then check balance.
// WHY: CPI mutates account; in-memory copy is stale until reload.
// ============================================================

// Uses same TransferAndCheck accounts as vulnerable; only handler differs (reload).

pub fn transfer_and_check(ctx: Context<TransferAndCheck>, amount: u64) -> Result<()> {
    let cpi_accounts = Transfer {
        from: ctx.accounts.from.to_account_info(),
        to: ctx.accounts.to.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
    };
    let cpi_ctx =
        CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::transfer(cpi_ctx, amount)?;

    ctx.accounts.from.reload()?;
    require!(
        ctx.accounts.from.amount >= MIN_BALANCE,
        ErrorCode::BalanceTooLow
    );
    msg!("SECURE: Check passed with reloaded balance");
    Ok(())
}
