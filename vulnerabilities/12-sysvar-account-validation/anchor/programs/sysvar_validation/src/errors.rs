use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid sysvar: clock account address mismatch")]
    InvalidSysvar,
}
