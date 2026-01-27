//! Constants for the Account Data Matching example

// Instruction discriminators
pub const DEPOSIT_VULNERABLE: u8 = 0;
pub const DEPOSIT_SECURE: u8 = 1;

// Account discriminator for Pool
pub const POOL_DISCRIMINATOR: [u8; 8] = [0x50, 0x4f, 0x4f, 0x4c, 0x5f, 0x5f, 0x5f, 0x5f]; // "POOL____"

// Account sizes
pub const POOL_SIZE: usize = 8 + 32 + 32 + 8 + 1; // disc + authority + mint + balance + bump

// Custom error codes
pub const ERROR_MINT_MISMATCH: u32 = 0;
pub const ERROR_OWNER_MISMATCH: u32 = 1;
