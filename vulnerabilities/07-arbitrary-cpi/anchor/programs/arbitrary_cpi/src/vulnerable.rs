use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use crate::TransferVulnerable;

// VULNERABLE: Doesn't verify CPI target program
pub fn transfer(ctx: Context<TransferVulnerable>, amount: u64) -> Result<()> {
    // Calls user-provided program without verification!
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
