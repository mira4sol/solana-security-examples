//! Constants for the Account Reinitialization example

// Instruction discriminators
pub const INIT_VULNERABLE: u8 = 0;
pub const INIT_SECURE: u8 = 1;

// Account discriminator
pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x52, 0x45, 0x49, 0x4e, 0x49, 0x54, 0x5f, 0x5f]; // "REINIT__"

// Custom error codes
pub const ERROR_ALREADY_INITIALIZED: u32 = 0;
