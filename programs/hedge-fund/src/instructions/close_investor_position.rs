use crate::{Fund, HedgeFundError, InvestorPosition};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct CloseInvestorPosition<'info> {
    #[account(
        mut,
        seeds = [b"fund", fund.manager.as_ref(), fund.name.as_bytes()],
        bump = fund.bump
    )]
    pub fund: Account<'info, Fund>,

    #[account(
        mut,
        close = investor,
        seeds = [b"position", fund.key().as_ref(), investor.key().as_ref()],
        bump = investor_position.bump,
        constraint = investor_position.shares == 0 @ HedgeFundError::InsufficientShares,
        constraint = investor_position.investor == investor.key() @ HedgeFundError::UnauthorizedManager
    )]
    pub investor_position: Account<'info, InvestorPosition>,

    #[account(mut)]
    pub investor: Signer<'info>,
}

pub fn handler(_ctx: Context<CloseInvestorPosition>) -> Result<()> {
    msg!("Investor position closed and rent reclaimed");
    Ok(())
}
