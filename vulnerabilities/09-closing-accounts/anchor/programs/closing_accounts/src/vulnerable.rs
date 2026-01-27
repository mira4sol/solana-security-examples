use anchor_lang::prelude::*;
use crate::CloseVulnerable;

// VULNERABLE: Doesn't zero account data
pub fn close(ctx: Context<CloseVulnerable>) -> Result<()> {
    let vault = &ctx.accounts.vault;
    let dest = &ctx.accounts.destination;
    
    // Transfer lamports but DON'T zero data!
    **dest.to_account_info().try_borrow_mut_lamports()? += vault.to_account_info().lamports();
    **vault.to_account_info().try_borrow_mut_lamports()? = 0;
    
    // Data is NOT zeroed - account can be revived!
    msg!("VULNERABLE: Closed without zeroing data");
    Ok(())
}
