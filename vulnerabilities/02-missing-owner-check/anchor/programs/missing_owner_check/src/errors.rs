use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized: caller is not the vault authority")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Insufficient funds in vault")]
    InsufficientFunds,
    #[msg("Invalid account owner")]
    InvalidOwner,
}
