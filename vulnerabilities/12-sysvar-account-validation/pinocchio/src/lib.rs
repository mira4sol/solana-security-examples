//! Sysvar Account Validation - Pinocchio implementation

#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use pinocchio_pubkey::declare_id;
use solana_program_error::ProgramError;

pub mod constants;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use state::*;

declare_id!("1111111111111111111111111111111C");

#[cfg(not(feature = "no-entrypoint"))]
mod entrypoint {
    pinocchio::program_entrypoint!(super::process_instruction);
    pinocchio::default_allocator!();
    pinocchio::nostd_panic_handler!();
}

pub fn process_instruction(
    program_id: &Address,
    accounts: &[AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    let (&discriminator, data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    match discriminator {
        INITIALIZE => instructions::initialize(program_id, accounts, data),
        USE_CLOCK_VULNERABLE => instructions::vulnerable::use_clock(accounts),
        USE_CLOCK_SECURE => instructions::secure::use_clock(accounts),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
