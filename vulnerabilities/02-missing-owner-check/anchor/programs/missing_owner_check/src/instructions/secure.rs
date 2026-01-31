use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::ErrorCode;

// ============================================================
// SECURE: Missing Owner Check - Fixed
// ============================================================
// 
// FIX: The account struct uses Account<'info, Vault> instead of
//      AccountInfo. Anchor automatically verifies:
//      1. Account owner == this program's ID
//      2. Account discriminator matches Vault
//      3. Account data deserializes correctly
// 
// WHY: Attackers cannot use fake accounts from other programs
//      because the owner check happens before deserialization.
// 
// ============================================================

/// ============================================================
/// SECURE: Withdraw accounts - WITH owner verification!
/// ============================================================
/// 
/// FIX: The vault field uses Account<'info, Vault> type
/// Anchor automatically verifies:
/// 1. The account is owned by this program
/// 2. The account data matches Vault structure
/// 3. The discriminator is correct
/// 
/// WHY: Attackers cannot pass fake accounts from other programs
/// 
/// ============================================================
#[derive(Accounts)]
pub struct WithdrawSecure<'info> {
    // ✅ SECURE: Account<> type verifies owner == this program
    #[account(
        mut,
        seeds = [b"vault", vault.authority.as_ref()],
        bump = vault.bump,
        has_one = authority
    )]
    pub vault: Account<'info, Vault>,
    
    pub authority: Signer<'info>,
}

pub fn withdraw(ctx: Context<WithdrawSecure>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    
    // ✅ SECURE: At this point, Anchor has ALREADY verified:
    // 1. vault.owner == program_id (owner check)
    // 2. vault.discriminator matches Vault (type check)
    // 3. vault.authority == authority.key (has_one constraint)
    // 4. authority has signed (Signer type)
    //
    // An attacker's fake account would fail the owner check!
    
    // Check sufficient balance
    if vault.balance < amount {
        return Err(ErrorCode::InsufficientFunds.into());
    }
    
    // Safe to deduct - account is verified as ours
    vault.balance = vault.balance.checked_sub(amount).ok_or(ErrorCode::Overflow)?;
    
    msg!("SECURE: Withdrew {} lamports", amount);
    msg!("Account owner verified as program: {}", ctx.program_id);
    
    Ok(())
}
