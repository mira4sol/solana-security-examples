//! PDA Bump Seed Canonicalization - Pinocchio Implementation
//!
//! This program demonstrates the PDA bump seed canonicalization vulnerability
//! using the Pinocchio framework (v0.10.1).

#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use pinocchio_pubkey::declare_id;
use solana_program_error::ProgramError;

pub mod constants;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use state::*;

declare_id!("11111111111111111111111111111115");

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
        INIT_VULNERABLE => instructions::vulnerable::initialize(accounts, data),
        INIT_SECURE => instructions::secure::verify(accounts, data),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
