//! Vulnerable play instruction - Insecure Randomness
//!
//! ============================================================
//! VULNERABILITY: Insecure Randomness
//! ============================================================
//!
//! ISSUE: Uses predictable on-chain data (clock slot) for randomness.
//!        Validators and sophisticated users can predict or manipulate
//!        the outcome.
//!
//! IMPACT: Games, lotteries, or any random-dependent logic can be
//!         exploited. Attackers can wait for favorable slots or
//!         front-run transactions.
//!
//! ============================================================

use pinocchio::{AccountView, ProgramResult};
use solana_program_error::ProgramError;

use crate::set_random_value;

pub fn play(accounts: &[AccountView]) -> ProgramResult {
    let [game, _player, clock_sysvar] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Parse slot from clock sysvar data (slot is at offset 0, 8 bytes)
    let clock_data = clock_sysvar.try_borrow()?;
    let slot = u64::from_le_bytes(clock_data[0..8].try_into().unwrap());

    // ⚠️ INSECURE: slot is completely predictable!
    // - Validators know the slot before processing
    // - Users can see current slot and wait for favorable ones
    // - This is NOT random, it's deterministic!
    let random = slot % 100;

    let mut game_data = game.try_borrow_mut()?;
    set_random_value(&mut game_data, random);

    Ok(())
}
