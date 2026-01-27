//! Constants for the Type Cosplay example

// Instruction discriminators
pub const WITHDRAW_VULNERABLE: u8 = 0;
pub const WITHDRAW_SECURE: u8 = 1;

// Account discriminators - different types have different discriminators
pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x56, 0x41, 0x55, 0x4c, 0x54, 0x5f, 0x5f, 0x5f]; // "VAULT___"
pub const USER_DISCRIMINATOR: [u8; 8] = [0x55, 0x53, 0x45, 0x52, 0x5f, 0x5f, 0x5f, 0x5f];  // "USER____"

// Custom error codes
pub const ERROR_INVALID_TYPE: u32 = 0;
