use anchor_lang::prelude::*;

pub mod vulnerable;
pub mod secure;

declare_id!("BnchrGW9M9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCK");

#[program]
pub mod missing_owner_check_anchor {
    use super::*;

    /// Initialize a new vault
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.authority = ctx.accounts.authority.key();
        vault.balance = 0;
        vault.bump = ctx.bumps.vault;
        Ok(())
    }

    /// Deposit funds into the vault
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.balance = vault.balance.checked_add(amount).ok_or(ErrorCode::Overflow)?;
        Ok(())
    }

    /// VULNERABLE: Withdraw without proper owner verification
    pub fn withdraw_vulnerable(ctx: Context<WithdrawVulnerable>, amount: u64) -> Result<()> {
        vulnerable::withdraw(ctx, amount)
    }

    /// SECURE: Withdraw with proper owner verification
    pub fn withdraw_secure(ctx: Context<WithdrawSecure>, amount: u64) -> Result<()> {
        secure::withdraw(ctx, amount)
    }
}

/// Vault account that stores funds
#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
    pub bump: u8,
}

/// Initialize a new vault
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    
    pub authority: Signer<'info>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

/// Deposit funds
#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.authority.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, Vault>,
}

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

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized: caller is not the vault authority")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Insufficient funds in vault")]
    InsufficientFunds,
    #[msg("Invalid account owner")]
    InvalidOwner,
}
