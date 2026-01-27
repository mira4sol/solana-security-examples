//! Constants for the Duplicate Mutable Accounts example

// Instruction discriminators
pub const TRANSFER_VULNERABLE: u8 = 0;
pub const TRANSFER_SECURE: u8 = 1;

// Custom error codes
pub const ERROR_DUPLICATE: u32 = 0;
