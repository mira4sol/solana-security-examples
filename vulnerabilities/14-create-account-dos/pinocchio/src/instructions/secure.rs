//! SECURE: Use different PDA or handle pre-funded (allocate+assign). Here: different logic path.

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

use crate::constants::{VAULT_DISCRIMINATOR, ERROR_PRE_FUNDED, ERROR_INVALID_PDA};
use crate::state::{set_authority, set_balance};

pub fn initialize(_program_id: &Address, accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [vault, _payer, authority, _system] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if vault.lamports() > 0 {
        return Err(ProgramError::Custom(ERROR_PRE_FUNDED));
    }
    let auth = authority.address().as_ref();
    let mut auth_arr = [0u8; 32];
    if auth.len() >= 32 {
        auth_arr.copy_from_slice(&auth[..32]);
    } else {
        return Err(ProgramError::Custom(ERROR_INVALID_PDA));
    }
    let mut data = vault.try_borrow_mut()?;
    data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    set_authority(&mut data, &auth_arr);
    set_balance(&mut data, 0);
    Ok(())
}
