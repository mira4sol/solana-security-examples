use anchor_lang::prelude::*;
use crate::state::Game;

// ============================================================
// VULNERABLE: Insecure Randomness
// ============================================================
// ISSUE: Uses predictable on-chain data (slot) for randomness
// IMPACT: Attacker can predict outcomes and exploit games/lotteries
// ============================================================

/// VULNERABLE: Uses slot for randomness
#[derive(Accounts)]
pub struct PlayVulnerable<'info> {
    #[account(mut)]
    pub game: Account<'info, Game>,
    pub player: Signer<'info>,
}

pub fn play(ctx: Context<PlayVulnerable>) -> Result<()> {
    let game = &mut ctx.accounts.game;
    let clock = Clock::get()?;
    
    // ⚠️ VULNERABLE: Attacker can predict slot!
    // On-chain data like slot, timestamp, blockhash are all
    // known to validators and can be manipulated or predicted
    //
    // Attack scenario:
    // 1. Attacker simulates transaction at different slots
    // 2. Only submits when slot produces favorable outcome
    // 3. Can win 100% of "random" games
    let random = clock.slot % 100;
    game.last_random = random;
    
    msg!("VULNERABLE: Used slot {} for random: {}", clock.slot, random);
    msg!("WARNING: This is predictable by attackers!");
    Ok(())
}
