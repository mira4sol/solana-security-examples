use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

// ============================================================
// VULNERABLE: Account Data Matching
// ============================================================
// 
// ISSUE: No verification that token account's mint matches pool's mint
// 
// IMPACT: Attacker can use wrong token accounts
// 
// ============================================================

pub fn process_deposit(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [pool, user_token_account, _user] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    // ⚠️ VULNERABLE: We don't verify user_token_account.mint == pool.mint!
    // Attacker can pass any token account
    
    let mut pool_data = pool.try_borrow_mut()?;
    let current = u64::from_le_bytes(pool_data[72..80].try_into().unwrap());
    let new_balance = current.checked_add(amount).ok_or(ProgramError::InvalidInstructionData)?;
    pool_data[72..80].copy_from_slice(&new_balance.to_le_bytes());

    Ok(())
}
