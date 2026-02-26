use crate::{Fund, HedgeFundError};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

const SECONDS_PER_YEAR: u64 = 31_536_000;

#[derive(Accounts)]
pub struct CollectFees<'info> {
    #[account(
        mut,
        seeds = [b"fund", fund.manager.as_ref(), fund.name.as_bytes()],
        bump = fund.bump,
        constraint = fund.manager == manager.key() @ HedgeFundError::UnauthorizedManager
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
        constraint = manager_token_account.owner == manager.key() @ HedgeFundError::InvalidTokenAccount,
        constraint = manager_token_account.mint == fund_vault.mint @ HedgeFundError::InvalidTokenAccount
    )]
    pub manager_token_account: InterfaceAccount<'info, TokenAccount>,

    pub manager: Signer<'info>,

    #[account(address = fund_vault.mint)]
    pub base_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<CollectFees>) -> Result<()> {
    let fund = &mut ctx.accounts.fund;
    let current_time = Clock::get()?.unix_timestamp;

    // Calculate time elapsed since last fee collection (clamped to 0 if negative)
    let time_elapsed = current_time
        .checked_sub(fund.last_fee_collection)
        .ok_or(HedgeFundError::MathOverflow)?
        .max(0) as u64;

    // Calculate management fee
    // Fee = (TVL * fee_bps * time_elapsed) / (10000 * seconds_per_year)
    let management_fee = (fund.total_value_locked as u128)
        .checked_mul(fund.management_fee_bps as u128)
        .ok_or(HedgeFundError::MathOverflow)?
        .checked_mul(time_elapsed as u128)
        .ok_or(HedgeFundError::MathOverflow)?
        .checked_div(10000)
        .ok_or(HedgeFundError::MathOverflow)?
        .checked_div(SECONDS_PER_YEAR as u128)
        .ok_or(HedgeFundError::MathOverflow)? as u64;

    // Calculate performance fee (only if above high water mark)
    let current_nav_per_share = if fund.total_shares > 0 {
        (fund.total_value_locked as u128)
            .checked_div(fund.total_shares as u128)
            .ok_or(HedgeFundError::MathOverflow)? as u64
    } else {
        0
    };

    let performance_fee = if current_nav_per_share > fund.high_water_mark {
        let gains = current_nav_per_share
            .checked_sub(fund.high_water_mark)
            .ok_or(HedgeFundError::MathOverflow)?;

        let total_gains = (gains as u128)
            .checked_mul(fund.total_shares as u128)
            .ok_or(HedgeFundError::MathOverflow)? as u64;

        (total_gains as u128)
            .checked_mul(fund.performance_fee_bps as u128)
            .ok_or(HedgeFundError::MathOverflow)?
            .checked_div(10000)
            .ok_or(HedgeFundError::MathOverflow)? as u64
    } else {
        0
    };

    let total_fees = management_fee
        .checked_add(performance_fee)
        .ok_or(HedgeFundError::MathOverflow)?;

    if total_fees > 0 {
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
            to: ctx.accounts.manager_token_account.to_account_info(),
            authority: fund.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
        token_interface::transfer_checked(cpi_ctx, total_fees, ctx.accounts.base_mint.decimals)?;

        fund.total_value_locked = fund
            .total_value_locked
            .checked_sub(total_fees)
            .ok_or(HedgeFundError::MathOverflow)?;
    }

    fund.last_fee_collection = current_time;

    msg!("Fees collected");
    msg!("Management fee: {}", management_fee);
    msg!("Performance fee: {}", performance_fee);
    msg!("Total fees: {}", total_fees);

    Ok(())
}
