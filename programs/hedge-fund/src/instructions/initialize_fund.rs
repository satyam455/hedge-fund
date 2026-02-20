use crate::{Fund, HedgeFundError};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

#[derive(Accounts)]
#[instruction(fund_name: String)]
pub struct InitializeFund<'info> {
    #[account(
        init,
        payer = manager,
        space = Fund::LEN,
        seeds = [b"fund", manager.key().as_ref(), fund_name.as_bytes()],
        bump
    )]
    pub fund: Account<'info, Fund>,

    #[account(
        init,
        payer = manager,
        token::mint = base_mint,
        token::authority = fund_vault,
        seeds = [b"vault", fund.key().as_ref()],
        bump
    )]
    pub fund_vault: InterfaceAccount<'info, TokenAccount>,

    pub base_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub manager: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    ctx: Context<InitializeFund>,
    fund_name: String,
    management_fee_bps: u16,
    performance_fee_bps: u16,
    min_deposit: u64,
    max_investors: u16,
) -> Result<()> {
    require!(fund_name.len() <= 50, HedgeFundError::FundNameTooLong);
    require!(
        management_fee_bps <= 1000,
        HedgeFundError::ManagementFeeTooHigh
    );
    require!(
        performance_fee_bps <= 3000,
        HedgeFundError::PerformanceFeeTooHigh
    );

    let fund = &mut ctx.accounts.fund;
    let vault_bump = ctx.bumps.fund_vault;
    let fund_bump = ctx.bumps.fund;

    fund.initialize(
        ctx.accounts.manager.key(),
        fund_name,
        management_fee_bps,
        performance_fee_bps,
        min_deposit,
        max_investors,
        vault_bump,
        fund_bump,
    );

    msg!("Fund Initialized: {}", fund.name);
    msg!("Manager: {}", fund.manager);
    msg!("Management fees: {}bps", fund.management_fee_bps);
    msg!("Performance fees: {}bps", fund.performance_fee_bps);

    Ok(())
}
