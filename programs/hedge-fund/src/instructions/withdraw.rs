use crate::{Fund, HedgeFundError, InvestorPosition};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

#[derive(Accounts)]
pub struct Withdraw<'info> {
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
        mut,
        seeds = [b"position", fund.key().as_ref(), investor.key().as_ref()],
        bump = investor_position.bump,
        constraint = investor_position.investor == investor.key() @ HedgeFundError::UnauthorizedManager
    )]
    pub investor_position: Account<'info, InvestorPosition>,

    #[account(
        mut,
        constraint = investor_token_account.owner == investor.key() @ HedgeFundError::InvalidTokenAccount,
        constraint = investor_token_account.mint == fund_vault.mint @ HedgeFundError::InvalidTokenAccount
    )]
    pub investor_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub investor: Signer<'info>,

    pub base_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<Withdraw>, shares: u64) -> Result<()> {
    let fund = &mut ctx.accounts.fund;
    let investor_position = &mut ctx.accounts.investor_position;

    require!(fund.is_active, HedgeFundError::FundPaused);
    require!(
        investor_position.shares >= shares,
        HedgeFundError::InsufficientShares
    );

    let withdrawal_amount = fund.calculate_withdrawal_amount(shares)?;

    require!(
        ctx.accounts.fund_vault.amount >= withdrawal_amount,
        HedgeFundError::InsufficientLiquidity
    );

    let fund_manager = fund.manager;
    let fund_name_bytes = fund.name.as_bytes().to_vec();
    let fund_bump = fund.bump;
    let seeds = &[
        b"fund" as &[u8],
        fund_manager.as_ref(),
        fund_name_bytes.as_ref(),
        &[fund_bump],
    ];
    let signer = &[&seeds[..]];

    let cpi_accounts = token_interface::TransferChecked {
        from: ctx.accounts.fund_vault.to_account_info(),
        mint: ctx.accounts.base_mint.to_account_info(),
        to: ctx.accounts.investor_token_account.to_account_info(),
        authority: fund.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
    token_interface::transfer_checked(cpi_ctx, withdrawal_amount, ctx.accounts.base_mint.decimals)?;

    investor_position.shares = investor_position
        .shares
        .checked_sub(shares)
        .ok_or(HedgeFundError::MathOverflow)?;

    investor_position.last_withdrawal = Clock::get()?.unix_timestamp;

    fund.total_shares = fund
        .total_shares
        .checked_sub(shares)
        .ok_or(HedgeFundError::MathOverflow)?;

    fund.total_value_locked = fund
        .total_value_locked
        .checked_sub(withdrawal_amount)
        .ok_or(HedgeFundError::MathOverflow)?;

    if investor_position.shares == 0 {
        fund.current_investors = fund.current_investors.saturating_sub(1);
    }

    msg!("Withdrawal successful");
    msg!("Shares redeemed: {}", shares);
    msg!("Amount withdrawn: {}", withdrawal_amount);
    msg!("Remaining shares: {}", investor_position.shares);

    Ok(())
}
