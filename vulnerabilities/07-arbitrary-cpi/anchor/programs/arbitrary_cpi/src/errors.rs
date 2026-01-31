use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid program for CPI")]
    InvalidProgram,
}
