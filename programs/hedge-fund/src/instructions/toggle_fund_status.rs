use crate::{Fund, HedgeFundError};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ToggleFundStatus<'info> {
    #[account(
        mut,
        seeds = [b"fund", fund.manager.as_ref(), fund.name.as_bytes()],
        bump = fund.bump,
        constraint = fund.manager == manager.key() @ HedgeFundError::UnauthorizedManager
    )]
    pub fund: Account<'info, Fund>,

    pub manager: Signer<'info>,
}

pub fn handler(ctx: Context<ToggleFundStatus>) -> Result<()> {
    let fund = &mut ctx.accounts.fund;

    fund.is_active = !fund.is_active;

    msg!("Fund status toggled");
    msg!(
        "Fund is now: {}",
        if fund.is_active { "ACTIVE" } else { "PAUSED" }
    );

    Ok(())
}
