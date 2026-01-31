use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

// ============================================================
// SECURE: Arbitrary CPI - Fixed
// ============================================================
// FIX: Program<'info, Token> validates the program ID
// WHY: Anchor verifies token_program.key() == Token::id()
// ============================================================

/// SECURE: Validates token program ID
#[derive(Accounts)]
pub struct TransferSecure<'info> {
    #[account(mut)]
    pub from: Account<'info, TokenAccount>,
    #[account(mut)]
    pub to: Account<'info, TokenAccount>,
    pub authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

pub fn transfer(ctx: Context<TransferSecure>, amount: u64) -> Result<()> {
    // ✅ SECURE: Anchor verified token_program is Token Program
    // Program<'info, Token> type ensures correct program ID
    let cpi_accounts = Transfer {
        from: ctx.accounts.from.to_account_info(),
        to: ctx.accounts.to.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::transfer(cpi_ctx, amount)?;
    
    msg!("SECURE: CPI to verified Token Program");
    Ok(())
}
