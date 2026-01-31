//! VULNERABLE: Uses clock account without verifying it is the real Clock sysvar.

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::state::set_last_slot;
use crate::{SLOT_RECORD_DISCRIMINATOR, ERROR_INVALID_ACCOUNT};

pub fn use_clock(accounts: &[AccountView]) -> ProgramResult {
    let [record, clock] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !record.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    }

    let mut rec_data = record.try_borrow_mut()?;
    if rec_data[0..8] != SLOT_RECORD_DISCRIMINATOR {
        return Err(ProgramError::Custom(ERROR_INVALID_ACCOUNT));
    }

    let clock_data = clock.try_borrow()?;
    let slot = u64::from_le_bytes(clock_data[0..8].try_into().unwrap());

    set_last_slot(&mut rec_data, slot);
    Ok(())
}
