use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("PDA must match seeds")]
    InvalidPda,
    #[msg("Account pre-funded; use secure init")]
    PreFundedAccount,
}
