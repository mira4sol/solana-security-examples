use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("FgX3BDua1qaoC4YRF884atXmByGwRE8ewiTLQLCXCAkm");

#[program]
pub mod insecure_randomness_anchor {
    use super::*;

    pub fn play_vulnerable(ctx: Context<PlayVulnerable>) -> Result<()> {
        instructions::vulnerable::play(ctx)
    }

    pub fn play_secure(ctx: Context<PlaySecure>) -> Result<()> {
        instructions::secure::play(ctx)
    }
}
