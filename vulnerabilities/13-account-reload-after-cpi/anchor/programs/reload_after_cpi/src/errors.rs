use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Balance too low after transfer")]
    BalanceTooLow,
}
