use anchor_lang::prelude::*;
use crate::CloseSecure;

// SECURE: Uses close constraint which zeros data
pub fn close(_ctx: Context<CloseSecure>) -> Result<()> {
    // Anchor's close constraint:
    // 1. Transfers all lamports to destination
    // 2. Zeros all account data
    // 3. Sets owner to System Program
    
    msg!("SECURE: Closed with data zeroed");
    Ok(())
}
