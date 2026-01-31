use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Account not properly closed")]
    ImproperClose,
}
