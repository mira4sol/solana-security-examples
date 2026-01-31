//! Instruction handlers for the Sysvar Account Validation example

pub mod secure;
pub mod vulnerable;

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

use crate::{SLOT_RECORD_DISCRIMINATOR, ERROR_ALREADY_INIT};

pub fn initialize(
    program_id: &Address,
    accounts: &[AccountView],
    _data: &[u8],
) -> ProgramResult {
    let [record, _payer, _system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !record.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }
    if unsafe { record.owner() } != program_id {
        return Err(ProgramError::IllegalOwner);
    }
    let mut data = record.try_borrow_mut()?;
    if data[0..8] == SLOT_RECORD_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_ALREADY_INIT));
    }
    data[0..8].copy_from_slice(&SLOT_RECORD_DISCRIMINATOR);
    crate::state::set_last_slot(&mut data, 0);
    Ok(())
}
