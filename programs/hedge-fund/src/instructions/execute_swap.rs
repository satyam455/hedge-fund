use crate::{Fund, HedgeFundError};
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke_signed};
use anchor_spl::token_interface::{TokenAccount, TokenInterface};

// Jupiter program ID (V6)
pub const JUPITER_PROGRAM_ID: &str = "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4";

#[derive(Accounts)]
pub struct ExecuteSwap<'info> {
    #[account(
        mut,
        seeds = [b"fund", fund_manager.key().as_ref(), fund.name.as_bytes()],
        bump = fund.bump,
        constraint = fund.manager == fund_manager.key() @ HedgeFundError::UnauthorizedManager
    )]
    pub fund: Account<'info, Fund>,

    #[account(
        mut,
        seeds = [b"vault", fund.key().as_ref()],
        bump = fund.vault_bump
    )]
    pub fund_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub source_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub destination_token_account: InterfaceAccount<'info, TokenAccount>,

    /// The fund manager who authorises the swap
    #[account(mut)]
    pub fund_manager: Signer<'info>,

    /// CHECK: Jupiter Program — verified by address constraint
    #[account(constraint = jupiter_program.key().to_string() == JUPITER_PROGRAM_ID @ HedgeFundError::InvalidJupiterProgram)]
    pub jupiter_program: AccountInfo<'info>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(
    ctx: Context<ExecuteSwap>,
    amount_in: u64,
    minimum_amount_out: u64,
    swap_data: Vec<u8>,
) -> Result<()> {
    let fund = &ctx.accounts.fund;

    require!(fund.is_active, HedgeFundError::FundPaused);

    let swap_instruction = build_jupiter_swap_instruction(&ctx, swap_data)?;

    let fund_manager = ctx.accounts.fund_manager.key();
    let fund_name_bytes = fund.name.as_bytes().to_vec();
    let fund_bump = fund.bump;
    let seeds = &[
        b"fund" as &[u8],
        fund_manager.as_ref(),
        fund_name_bytes.as_ref(),
        &[fund_bump],
    ];
    let signer = &[&seeds[..]];

    invoke_signed(
        &swap_instruction,
        &[
            ctx.accounts.source_token_account.to_account_info(),
            ctx.accounts.destination_token_account.to_account_info(),
            ctx.accounts.fund_vault.to_account_info(),
            ctx.accounts.jupiter_program.to_account_info(),
            ctx.accounts.token_program.to_account_info(),
        ],
        signer,
    )?;

    msg!("Swap Success");
    msg!("Amount in: {}", amount_in);
    msg!("Min Amount Out: {}", minimum_amount_out);

    Ok(())
}

fn build_jupiter_swap_instruction(
    ctx: &Context<ExecuteSwap>,
    swap_data: Vec<u8>,
) -> Result<Instruction> {
    Ok(Instruction {
        program_id: ctx.accounts.jupiter_program.key(),
        accounts: vec![],
        data: swap_data,
    })
}
