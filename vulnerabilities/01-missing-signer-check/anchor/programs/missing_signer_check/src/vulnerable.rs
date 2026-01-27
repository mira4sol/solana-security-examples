use anchor_lang::prelude::*;
use crate::{WithdrawVulnerable, ErrorCode};

// ============================================================
// VULNERABLE: Missing Signer Check
// ============================================================
// 
// ISSUE: This function does not verify that the authority account
//        has signed the transaction. The account struct uses
//        `AccountInfo` instead of `Signer`.
// 
// IMPACT: Any attacker can withdraw funds by simply passing the
//         vault's authority pubkey without proving ownership.
//         Complete loss of funds is possible.
// 
// ============================================================

pub fn withdraw(ctx: Context<WithdrawVulnerable>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // ⚠️ VULNERABLE: We check if the pubkey matches, but we DON'T
    // verify that the authority actually SIGNED this transaction!
    // 
    // An attacker can pass the correct authority pubkey without
    // having the private key - the check below will pass!
    if ctx.accounts.authority.key() != vault.authority {
        return Err(ErrorCode::Unauthorized.into());
    }
    
    // Check sufficient balance
    if vault.balance < amount {
        return Err(ErrorCode::InsufficientFunds.into());
    }
    
    // Deduct from vault
    // ⚠️ This executes even though we never verified the signature!
    vault.balance = vault.balance.checked_sub(amount).ok_or(ErrorCode::Overflow)?;
    
    msg!("VULNERABLE: Withdrew {} lamports", amount);
    msg!("WARNING: No signer verification was performed!");
    
    Ok(())
}
