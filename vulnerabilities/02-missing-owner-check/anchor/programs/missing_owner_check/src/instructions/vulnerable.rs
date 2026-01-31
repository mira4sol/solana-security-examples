use anchor_lang::prelude::*;
use crate::errors::ErrorCode;

// ============================================================
// VULNERABLE: Missing Owner Check
// ============================================================
// 
// ISSUE: This function accepts an AccountInfo without verifying
//        that the account is owned by this program. An attacker
//        can create a fake account owned by System Program with
//        a data layout that makes them the authority.
// 
// IMPACT: Complete theft - attacker bypasses all authorization
//         by controlling the account data.
// 
// ============================================================

/// ============================================================
/// VULNERABLE: Withdraw accounts - NO owner verification!
/// ============================================================
/// 
/// ISSUE: The vault field uses AccountInfo instead of Account<Vault>
/// This means we accept ANY account regardless of which program owns it.
/// An attacker can create a fake account owned by System Program with
/// malicious data layout.
/// 
/// IMPACT: Complete theft - attacker creates fake vault with themselves
/// as authority.
/// 
/// ============================================================
#[derive(Accounts)]
pub struct WithdrawVulnerable<'info> {
    // ⚠️ VULNERABLE: Using AccountInfo doesn't verify owner!
    // An attacker can pass an account owned by System Program
    // with fake data that makes them the "authority"
    /// CHECK: Intentionally vulnerable - no owner check
    #[account(mut)]
    pub vault: AccountInfo<'info>,
    
    pub authority: Signer<'info>,
}

pub fn withdraw(ctx: Context<WithdrawVulnerable>, amount: u64) -> Result<()> {
    let vault_info = &ctx.accounts.vault;
    
    // ⚠️ VULNERABLE: We manually deserialize without checking owner!
    // The Account<> type would check this automatically, but we're
    // using raw AccountInfo.
    //
    // An attacker can create a System Program-owned account with:
    // - discriminator matching Vault
    // - authority set to attacker's pubkey
    // - any balance they want
    
    let vault_data = vault_info.try_borrow_data()?;
    
    // Skip 8-byte discriminator (Anchor adds this)
    let authority_bytes: [u8; 32] = vault_data[8..40].try_into().unwrap();
    let authority = Pubkey::from(authority_bytes);
    
    let balance = u64::from_le_bytes(vault_data[40..48].try_into().unwrap());
    
    // Check authority matches signer
    // ⚠️ This check passes if attacker set themselves as authority!
    if ctx.accounts.authority.key() != authority {
        return Err(ErrorCode::Unauthorized.into());
    }
    
    // Check sufficient balance
    if balance < amount {
        return Err(ErrorCode::InsufficientFunds.into());
    }
    
    // Update balance
    drop(vault_data);
    let mut vault_data = vault_info.try_borrow_mut_data()?;
    let new_balance = balance.checked_sub(amount).ok_or(ErrorCode::Overflow)?;
    vault_data[40..48].copy_from_slice(&new_balance.to_le_bytes());
    
    msg!("VULNERABLE: Withdrew {} lamports", amount);
    msg!("WARNING: No owner verification was performed!");
    
    Ok(())
}
