use anchor_lang::prelude::*;

pub mod vulnerable;
pub mod secure;

declare_id!("AnchrGW8M9v6cGQkNxpXYu7M3g5kVzUKLgJhH6YZ5VCJ");

#[program]
pub mod missing_signer_check_anchor {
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

    /// VULNERABLE: Withdraw without proper signer verification
    /// This instruction demonstrates the vulnerability
    pub fn withdraw_vulnerable(ctx: Context<WithdrawVulnerable>, amount: u64) -> Result<()> {
        vulnerable::withdraw(ctx, amount)
    }

    /// SECURE: Withdraw with proper signer verification
    /// This instruction demonstrates the fix
    pub fn withdraw_secure(ctx: Context<WithdrawSecure>, amount: u64) -> Result<()> {
        secure::withdraw(ctx, amount)
    }
}

/// Vault account that stores funds
#[account]
#[derive(InitSpace)]
pub struct Vault {
    /// The authority that can withdraw funds
    pub authority: Pubkey,
    /// Current balance in lamports
    pub balance: u64,
    /// PDA bump seed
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
    
    /// CHECK: Authority for the vault - just storing the pubkey
    pub authority: AccountInfo<'info>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

/// Deposit funds into the vault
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
/// VULNERABLE: Withdraw accounts - NO signer verification!
/// ============================================================
/// 
/// ISSUE: The authority field uses AccountInfo instead of Signer
/// This means ANYONE can pass any pubkey as authority without proving
/// they control it.
/// 
/// IMPACT: Complete loss of funds - attacker can drain any vault
/// 
/// ============================================================
#[derive(Accounts)]
pub struct WithdrawVulnerable<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.authority.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, Vault>,
    
    // ⚠️ VULNERABLE: Using AccountInfo instead of Signer!
    // Anyone can pass any pubkey here without signing
    /// CHECK: This is intentionally vulnerable for demonstration
    pub authority: AccountInfo<'info>,
}

/// ============================================================
/// SECURE: Withdraw accounts - WITH signer verification!
/// ============================================================
/// 
/// FIX: The authority field uses Signer<'info> type
/// Anchor automatically verifies the signature at runtime
/// 
/// WHY: The transaction will fail if authority hasn't signed,
/// preventing unauthorized withdrawals
/// 
/// ============================================================
#[derive(Accounts)]
pub struct WithdrawSecure<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.authority.as_ref()],
        bump = vault.bump,
        has_one = authority  // Also verify authority matches vault.authority
    )]
    pub vault: Account<'info, Vault>,
    
    // ✅ SECURE: Using Signer type enforces signature verification
    pub authority: Signer<'info>,
}

/// Custom error codes
#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized: caller is not the vault authority")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Insufficient funds in vault")]
    InsufficientFunds,
}
