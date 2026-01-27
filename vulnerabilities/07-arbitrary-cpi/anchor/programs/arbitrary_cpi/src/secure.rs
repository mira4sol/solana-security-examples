use anchor_lang::prelude::*;
use anchor_spl::token::{self, Transfer};
use crate::TransferSecure;

// SECURE: Program<'info, Token> validates the program ID
pub fn transfer(ctx: Context<TransferSecure>, amount: u64) -> Result<()> {
    // Safe - Anchor verified token_program is Token Program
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
