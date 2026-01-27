#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

pub mod secure;
pub mod vulnerable;

pub const WITHDRAW_VULNERABLE: u8 = 0;
pub const WITHDRAW_SECURE: u8 = 1;

pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x56, 0x41, 0x55, 0x4c, 0x54, 0x5f, 0x5f, 0x5f];
pub const USER_DISCRIMINATOR: [u8; 8] = [0x55, 0x53, 0x45, 0x52, 0x5f, 0x5f, 0x5f, 0x5f];

pub const ERROR_INVALID_TYPE: u32 = 0;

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
        WITHDRAW_VULNERABLE => vulnerable::process(accounts, rest),
        WITHDRAW_SECURE => secure::process(accounts, rest),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
