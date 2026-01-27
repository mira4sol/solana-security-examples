#![no_std]

use pinocchio::{AccountView, Address, ProgramResult};
use solana_program_error::ProgramError;

pub mod secure;
pub mod vulnerable;

pub const DEPOSIT_VULNERABLE: u8 = 0;
pub const DEPOSIT_SECURE: u8 = 1;

pub const POOL_DISCRIMINATOR: [u8; 8] = [0x50, 0x4f, 0x4f, 0x4c, 0x5f, 0x5f, 0x5f, 0x5f];
pub const POOL_SIZE: usize = 8 + 32 + 32 + 8 + 1; // disc + authority + mint + balance + bump

pub const ERROR_MINT_MISMATCH: u32 = 0;
pub const ERROR_OWNER_MISMATCH: u32 = 1;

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
        DEPOSIT_VULNERABLE => vulnerable::process_deposit(accounts, data),
        DEPOSIT_SECURE => secure::process_deposit(program_id, accounts, data),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

pub fn get_pool_mint(pool_data: &[u8]) -> Address {
    let mut mint_bytes = [0u8; 32];
    mint_bytes.copy_from_slice(&pool_data[40..72]);
    Address::from(mint_bytes)
}
