//! Constants for the Missing Owner Check example

// Instruction discriminators
pub const INITIALIZE: u8 = 0;
pub const DEPOSIT: u8 = 1;
pub const WITHDRAW_VULNERABLE: u8 = 2;
pub const WITHDRAW_SECURE: u8 = 3;

// Account discriminator for Vault
pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x4f, 0x57, 0x4e, 0x45, 0x52, 0x5f, 0x5f, 0x5f]; // "OWNER___"

// Account sizes
pub const VAULT_SIZE: usize = 8 + 32 + 8 + 1; // discriminator + authority + balance + bump

// Custom error codes
pub const ERROR_UNAUTHORIZED: u32 = 0;
pub const ERROR_OVERFLOW: u32 = 1;
pub const ERROR_INSUFFICIENT_FUNDS: u32 = 2;
pub const ERROR_INVALID_ACCOUNT: u32 = 3;
pub const ERROR_ALREADY_INITIALIZED: u32 = 4;
pub const ERROR_INVALID_OWNER: u32 = 5;
