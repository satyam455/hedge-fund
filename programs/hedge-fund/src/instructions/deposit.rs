use crate::{Fund, HedgeFundError, InvestorPosition};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"fund", fund.manager.as_ref(), fund.name.as_bytes()],
        bump = fund.bump
    )]
    pub fund: Account<'info, Fund>,

    #[account(
        mut,
        seeds = [b"vault", fund.key().as_ref()],
        bump = fund.vault_bump
    )]
    pub fund_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = investor,
        space = InvestorPosition::LEN,
        seeds = [b"position", fund.key().as_ref(), investor.key().as_ref()],
        bump
    )]
    pub investor_position: Account<'info, InvestorPosition>,

    #[account(
        mut,
        constraint = investor_token_account.owner == investor.key() @ HedgeFundError::InvalidTokenAccount,
        constraint = investor_token_account.mint == fund_vault.mint @ HedgeFundError::InvalidTokenAccount,
    )]
    pub investor_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub investor: Signer<'info>,

    pub base_mint: InterfaceAccount<'info, Mint>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let fund = &mut ctx.accounts.fund;
    let investor_position = &mut ctx.accounts.investor_position;

    require!(fund.is_active, HedgeFundError::FundPaused);
    require!(
        amount >= fund.min_deposit,
        HedgeFundError::DepositBelowMinimum
    );

    let is_new_investor = investor_position.shares == 0;

    if is_new_investor {
        require!(
            fund.current_investors < fund.max_investors,
            HedgeFundError::MaxInvestorsReached
        );
    }

    let shares = fund.calculate_shares_for_deposit(amount)?;

    let cpi_accounts = token_interface::TransferChecked {
        from: ctx.accounts.investor_token_account.to_account_info(),
        mint: ctx.accounts.base_mint.to_account_info(),
        to: ctx.accounts.fund_vault.to_account_info(),
        authority: ctx.accounts.investor.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    token_interface::transfer_checked(cpi_ctx, amount, ctx.accounts.base_mint.decimals)?;

    fund.total_value_locked = fund
        .total_value_locked
        .checked_add(amount)
        .ok_or(HedgeFundError::MathOverflow)?;

    if is_new_investor {
        investor_position.initialize(
            ctx.accounts.investor.key(),
            fund.key(),
            shares,
            amount,
            ctx.bumps.investor_position,
        );
        fund.current_investors += 1;
    } else {
        investor_position.shares = investor_position
            .shares
            .checked_add(shares)
            .ok_or(HedgeFundError::MathOverflow)?;
    }

    msg!("Deposit successful");
    msg!("Amount: {}", amount);
    msg!("Shares issued: {}", shares);
    msg!("Investor total shares: {}", investor_position.shares);

    Ok(())
}
