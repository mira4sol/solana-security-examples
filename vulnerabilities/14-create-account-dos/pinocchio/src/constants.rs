pub const INIT_VULNERABLE: u8 = 0;
pub const INIT_SECURE: u8 = 1;

pub const VAULT_DISCRIMINATOR: [u8; 8] = [0x56, 0x41, 0x55, 0x4c, 0x54, 0x31, 0x34, 0x5f]; // "VAULT14_"
pub const VAULT_SIZE: usize = 8 + 32 + 8;
pub const ERROR_PRE_FUNDED: u32 = 0;
pub const ERROR_INVALID_PDA: u32 = 1;
