#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

pub mod secure;
pub mod vulnerable;

pub const CLOSE_VULNERABLE: u8 = 0;
pub const CLOSE_SECURE: u8 = 1;

#[cfg(not(feature = "no-entrypoint"))]
mod entrypoint {
    pinocchio::program_entrypoint!(super::process_instruction);
    pinocchio::default_allocator!();
    pinocchio::nostd_panic_handler!();
}

pub fn process_instruction(
    _program_id: &Address,
    accounts: &[AccountView],
    data: &[u8],
) -> ProgramResult {
    let (&disc, _rest) = data.split_first().ok_or(ProgramError::InvalidInstructionData)?;
    match disc {
        CLOSE_VULNERABLE => vulnerable::process(accounts),
        CLOSE_SECURE => secure::process(accounts),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
