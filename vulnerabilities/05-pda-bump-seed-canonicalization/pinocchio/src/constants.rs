//! Constants for the PDA Bump Seed Canonicalization example

// Instruction discriminators
pub const INIT_VULNERABLE: u8 = 0;
pub const INIT_SECURE: u8 = 1;

// Account discriminator
pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x50, 0x44, 0x41, 0x5f, 0x42, 0x55, 0x4d, 0x50]; // "PDA_BUMP"

// Custom error codes
pub const ERROR_INVALID_BUMP: u32 = 0;
