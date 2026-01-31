use anchor_lang::prelude::*;

// ============================================================
// VULNERABLE: Owner Change Without Verification
// ============================================================
// ISSUE: CPI with mutable account, no owner check before/after.
// IMPACT: If CPI target changes owner, program continues with wrong assumption.
// ============================================================

#[derive(Accounts)]
pub struct CpiVulnerable<'info> {
    /// CHECK: Intentionally vulnerable; no owner check
    #[account(mut)]
    pub mutable_account: AccountInfo<'info>,
    /// CHECK: CPI target (e.g. system program)
    pub cpi_target: AccountInfo<'info>,
}

pub fn cpi(ctx: Context<CpiVulnerable>) -> Result<()> {
    let _ = (&ctx.accounts.mutable_account, &ctx.accounts.cpi_target);
    // Simulate CPI: in production, invoke(cpi_target, [mutable_account, ...]).
    // VULNERABLE: No owner check before or after CPI.
    msg!("VULNERABLE: CPI done, no owner check");
    Ok(())
}
