use anchor_lang::prelude::*;
use crate::state::Game;

// ============================================================
// SECURE: Insecure Randomness - Fixed
// ============================================================
// FIX: Would use VRF oracle for randomness
// WHY: VRF provides cryptographically verifiable randomness
//      that cannot be predicted or manipulated
// ============================================================

/// SECURE: Would use VRF oracle
/// In production, this would include a VRF oracle account for true randomness
#[derive(Accounts)]
pub struct PlaySecure<'info> {
    #[account(mut)]
    pub game: Account<'info, Game>,
    pub player: Signer<'info>,
    // VRF oracle account would go here in a real implementation
}

/// NOTE: This is a simplified example. Real implementation
/// would integrate with Switchboard or Chainlink VRF.
pub fn play(_ctx: Context<PlaySecure>) -> Result<()> {
    // ✅ SECURE: In production, you would:
    //
    // 1. Request randomness from VRF oracle
    //    - Call the oracle program to request a random value
    //    - Pay the oracle fee
    //
    // 2. Wait for oracle callback with verifiable random value
    //    - Oracle generates random value off-chain
    //    - Provides cryptographic proof of randomness
    //
    // 3. Verify and use the random value
    //    - Anyone can verify the proof on-chain
    //    - Random value cannot be predicted or manipulated
    //
    // Popular VRF providers:
    // - Switchboard VRF: https://docs.switchboard.xyz/
    // - Chainlink VRF: https://docs.chain.link/vrf
    
    msg!("SECURE: Would use VRF oracle for true randomness");
    msg!("See Switchboard or Chainlink for VRF integration");
    
    Ok(())
}
