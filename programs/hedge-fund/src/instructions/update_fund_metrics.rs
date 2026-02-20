use crate::{Fund, HedgeFundError};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::TokenAccount;

#[derive(Accounts)]
pub struct UpdateFundMetrics<'info> {
    #[account(
        mut,
        seeds = [b"fund", fund.manager.as_ref(), fund.name.as_bytes()],
        bump = fund.bump
    )]
    pub fund: Account<'info, Fund>,

    #[account(
        seeds = [b"vault", fund.key().as_ref()],
        bump = fund.vault_bump
    )]
    pub fund_vault: InterfaceAccount<'info, TokenAccount>,

    /// CHECK: Can be called by anyone to update metrics
    pub caller: Signer<'info>,
}

pub fn handler(ctx: Context<UpdateFundMetrics>) -> Result<()> {
    let fund = &mut ctx.accounts.fund;
    let vault = &ctx.accounts.fund_vault;

    let current_balance = vault.amount;
    fund.total_value_locked = current_balance;

    let current_nav_per_share = if fund.total_shares > 0 {
        (fund.total_value_locked as u128)
            .checked_div(fund.total_shares as u128)
            .ok_or(HedgeFundError::MathOverflow)? as u64
    } else {
        0
    };

    if current_nav_per_share > fund.high_water_mark {
        fund.high_water_mark = current_nav_per_share;
    }

    msg!("Fund metrics updated");
    msg!("Total Value Locked: {}", fund.total_value_locked);
    msg!("Total Shares: {}", fund.total_shares);
    msg!("NAV per Share: {}", current_nav_per_share);
    msg!("High Water Mark: {}", fund.high_water_mark);

    Ok(())
}
