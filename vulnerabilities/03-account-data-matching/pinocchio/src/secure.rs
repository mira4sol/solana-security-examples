use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;
use crate::{get_pool_mint, ERROR_MINT_MISMATCH};

// ============================================================
// SECURE: Account Data Matching - Fixed
// ============================================================
// 
// FIX: Verify token account's mint matches pool's expected mint
// 
// ============================================================

pub fn process_deposit(
    _program_id: &Address,
    accounts: &[AccountView],
    data: &[u8],
) -> ProgramResult {
    let [pool, user_token_account, _user] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());

    let pool_data = pool.try_borrow()?;
    let expected_mint = get_pool_mint(&pool_data);
    drop(pool_data);

    // ✅ SECURE: Verify token account mint matches pool mint
    let token_data = user_token_account.try_borrow()?;
    let mut token_mint_bytes = [0u8; 32];
    token_mint_bytes.copy_from_slice(&token_data[0..32]);
    let token_mint = Address::from(token_mint_bytes);

    if token_mint != expected_mint {
        return Err(ProgramError::Custom(ERROR_MINT_MISMATCH));
    }
    drop(token_data);

    let mut pool_data = pool.try_borrow_mut()?;
    let current = u64::from_le_bytes(pool_data[72..80].try_into().unwrap());
    let new_balance = current.checked_add(amount).ok_or(ProgramError::InvalidInstructionData)?;
    pool_data[72..80].copy_from_slice(&new_balance.to_le_bytes());

    Ok(())
}
