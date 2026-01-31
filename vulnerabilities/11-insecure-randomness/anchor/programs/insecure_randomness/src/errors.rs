use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Randomness source is insecure")]
    InsecureRandomness,
}
