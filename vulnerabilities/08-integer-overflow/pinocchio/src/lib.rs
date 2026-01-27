#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

pub mod secure;
pub mod vulnerable;

pub const WITHDRAW_VULNERABLE: u8 = 0;
pub const WITHDRAW_SECURE: u8 = 1;

pub const ERROR_OVERFLOW: u32 = 0;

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
    let (&disc, rest) = data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;
    match disc {
        WITHDRAW_VULNERABLE => vulnerable::process(accounts, rest),
        WITHDRAW_SECURE => secure::process(accounts, rest),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
