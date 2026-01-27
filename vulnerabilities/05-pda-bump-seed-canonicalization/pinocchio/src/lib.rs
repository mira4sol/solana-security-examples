#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

pub mod secure;
pub mod vulnerable;

pub const INIT_VULNERABLE: u8 = 0;
pub const INIT_SECURE: u8 = 1;

pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x50, 0x44, 0x41, 0x5f, 0x42, 0x55, 0x4d, 0x50];
pub const ERROR_INVALID_BUMP: u32 = 0;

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
    let (&disc, rest) = data.split_first().ok_or(ProgramError::InvalidInstructionData)?;
    match disc {
        INIT_VULNERABLE => vulnerable::process(accounts, rest),
        INIT_SECURE => secure::process(accounts, rest),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
