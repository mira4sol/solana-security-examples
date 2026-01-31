//! VULNERABLE: Create Account DoS. Standard init; pre-funded PDA -> create fails -> DoS.

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

use crate::constants::{VAULT_DISCRIMINATOR, ERROR_PRE_FUNDED};
use crate::state::{set_authority, set_balance};

pub fn initialize(_program_id: &Address, accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [vault, _payer, _authority, _system] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if vault.lamports() > 0 {
        return Err(ProgramError::Custom(ERROR_PRE_FUNDED));
    }
    let mut data = vault.try_borrow_mut()?;
    data[0..8].copy_from_slice(&VAULT_DISCRIMINATOR);
    set_authority(&mut data, &[0u8; 32]);
    set_balance(&mut data, 0);
    Ok(())
}
