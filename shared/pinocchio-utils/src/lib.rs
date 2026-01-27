//! Shared utilities for Pinocchio security example tests
//!
//! This crate provides common test helpers and utilities used across
//! all Pinocchio security examples.

#![no_std]

use pinocchio::Address;
use solana_program_error::ProgramError;

/// Standard test vault account size
pub const VAULT_ACCOUNT_SIZE: usize = 8 + 32 + 8; // discriminator + authority + balance

/// Common error codes used across security examples
pub mod errors {
    /// Unauthorized access attempted
    pub const UNAUTHORIZED: u32 = 0;
    /// Invalid account owner
    pub const INVALID_OWNER: u32 = 1;
    /// Account already initialized
    pub const ALREADY_INITIALIZED: u32 = 2;
    /// Account not initialized
    pub const NOT_INITIALIZED: u32 = 3;
    /// Invalid PDA
    pub const INVALID_PDA: u32 = 4;
    /// Arithmetic overflow
    pub const OVERFLOW: u32 = 5;
    /// Invalid account data
    pub const INVALID_DATA: u32 = 6;
    /// Duplicate accounts
    pub const DUPLICATE_ACCOUNTS: u32 = 7;
}

/// Check if two addresses are equal
#[inline]
pub fn addresses_equal(a: &Address, b: &Address) -> bool {
    a == b
}

/// Verify that an account is owned by the expected program
#[inline]
pub fn verify_owner(account_owner: &Address, expected_owner: &Address) -> Result<(), ProgramError> {
    if account_owner != expected_owner {
        return Err(ProgramError::Custom(errors::INVALID_OWNER));
    }
    Ok(())
}

/// Safe addition with overflow check
#[inline]
pub fn safe_add(a: u64, b: u64) -> Result<u64, ProgramError> {
    a.checked_add(b).ok_or(ProgramError::Custom(errors::OVERFLOW))
}

/// Safe subtraction with underflow check
#[inline]
pub fn safe_sub(a: u64, b: u64) -> Result<u64, ProgramError> {
    a.checked_sub(b).ok_or(ProgramError::Custom(errors::OVERFLOW))
}

/// Safe multiplication with overflow check
#[inline]
pub fn safe_mul(a: u64, b: u64) -> Result<u64, ProgramError> {
    a.checked_mul(b).ok_or(ProgramError::Custom(errors::OVERFLOW))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_add() {
        assert_eq!(safe_add(1, 2).unwrap(), 3);
        assert!(safe_add(u64::MAX, 1).is_err());
    }

    #[test]
    fn test_safe_sub() {
        assert_eq!(safe_sub(5, 3).unwrap(), 2);
        assert!(safe_sub(1, 2).is_err());
    }

    #[test]
    fn test_safe_mul() {
        assert_eq!(safe_mul(3, 4).unwrap(), 12);
        assert!(safe_mul(u64::MAX, 2).is_err());
    }
}
