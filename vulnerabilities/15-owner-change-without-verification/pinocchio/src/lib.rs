//! Owner Change Without Verification - Pinocchio implementation

#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use pinocchio_pubkey::declare_id;
use solana_program_error::ProgramError;

pub mod constants;
pub mod instructions;
pub mod state;

pub use constants::*;

declare_id!("1111111111111111111111111111111F");

#[cfg(not(feature = "no-entrypoint"))]
mod entrypoint {
    pinocchio::program_entrypoint!(super::process_instruction);
    pinocchio::default_allocator!();
    pinocchio::nostd_panic_handler!();
}

pub fn process_instruction(
    _program_id: &Address,
    accounts: &[AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    let (&discriminator, data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    match discriminator {
        CPI_VULNERABLE => instructions::vulnerable::cpi(accounts, data),
        CPI_SECURE => instructions::secure::cpi(accounts, data),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
