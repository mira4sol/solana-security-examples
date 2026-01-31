use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Token account mint does not match pool mint")]
    MintMismatch,
    #[msg("Token account owner does not match user")]
    OwnerMismatch,
    #[msg("Arithmetic overflow")]
    Overflow,
}
