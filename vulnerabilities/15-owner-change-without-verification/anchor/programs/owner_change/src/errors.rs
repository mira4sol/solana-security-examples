use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Account owner changed unexpectedly during CPI")]
    OwnerChanged,
}
