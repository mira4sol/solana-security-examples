use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Duplicate accounts not allowed")]
    DuplicateAccount,
}
