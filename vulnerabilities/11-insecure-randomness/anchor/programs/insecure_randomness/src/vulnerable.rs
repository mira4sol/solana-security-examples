use anchor_lang::prelude::*;
use crate::PlayVulnerable;

// VULNERABLE: Uses predictable slot for randomness
pub fn play(ctx: Context<PlayVulnerable>) -> Result<()> {
    let game = &mut ctx.accounts.game;
    let clock = Clock::get()?;
    
    // INSECURE: Attacker can predict slot!
    let random = clock.slot % 100;
    game.last_random = random;
    
    msg!("VULNERABLE: Used slot {} for random: {}", clock.slot, random);
    msg!("WARNING: This is predictable by attackers!");
    Ok(())
}
