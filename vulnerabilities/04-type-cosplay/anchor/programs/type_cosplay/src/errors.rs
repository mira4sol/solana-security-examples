use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid account type")]
    InvalidAccountType,
    #[msg("Insufficient funds")]
    InsufficientFunds,
}
