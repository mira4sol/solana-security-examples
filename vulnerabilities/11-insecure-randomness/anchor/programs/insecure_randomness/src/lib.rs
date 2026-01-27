use anchor_lang::prelude::*;

pub mod secure;
pub mod vulnerable;

declare_id!("FgX3BDua1qaoC4YRF884atXmByGwRE8ewiTLQLCXCAkm");

#[program]
pub mod insecure_randomness_anchor {
    use super::*;

    pub fn play_vulnerable(ctx: Context<PlayVulnerable>) -> Result<()> {
        vulnerable::play(ctx)
    }

    pub fn play_secure(ctx: Context<PlaySecure>) -> Result<()> {
        secure::play(ctx)
    }
}

#[account]
#[derive(InitSpace)]
pub struct Game {
    pub authority: Pubkey,
    pub last_random: u64,
}

/// VULNERABLE: Uses slot for randomness
#[derive(Accounts)]
pub struct PlayVulnerable<'info> {
    #[account(mut)]
    pub game: Account<'info, Game>,
    pub player: Signer<'info>,
}

/// SECURE: Would use VRF oracle
/// In production, this would include a VRF oracle account for true randomness
#[derive(Accounts)]
pub struct PlaySecure<'info> {
    #[account(mut)]
    pub game: Account<'info, Game>,
    pub player: Signer<'info>,
    // VRF oracle account would go here in a real implementation
}

#[error_code]
pub enum ErrorCode {
    #[msg("Randomness source is insecure")]
    InsecureRandomness,
}
