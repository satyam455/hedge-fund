use anchor_lang::prelude::*;

declare_id!("3YsDwRCoX2wFpou2c2dwdfN9xH1SJfBvtfP9onSe3SuT");

pub mod error;
pub mod instructions;
pub mod state;

use error::*;
use instructions::*;
use state::*;

#[program]
pub mod hedge_fund {
    use super::*;

    /// Initialize a new hedge fund
    pub fn initialize_fund(
        ctx: Context<InitializeFund>,
        fund_name: String,
        management_fee_bps: u16,
        performance_fee_bps: u16,
        min_deposit: u64,
        max_investors: u16,
    ) -> Result<()> {
        instructions::initialize_fund::handler(
            ctx,
            fund_name,
            management_fee_bps,
            performance_fee_bps,
            min_deposit,
            max_investors,
        )
    }

    /// Investor deposits funds into the hedge fund
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    /// Investor withdraws their share from the fund
    pub fn withdraw(ctx: Context<Withdraw>, shares: u64) -> Result<()> {
        instructions::withdraw::handler(ctx, shares)
    }

    /// Fund manager executes a swap via Jupiter
    pub fn execute_swap(
        ctx: Context<ExecuteSwap>,
        amount_in: u64,
        minimum_amount_out: u64,
        swap_data: Vec<u8>,
    ) -> Result<()> {
        instructions::execute_swap::handler(ctx, amount_in, minimum_amount_out, swap_data)
    }

    /// Update fund metrics (NAV calculation)
    pub fn update_fund_metrics(ctx: Context<UpdateFundMetrics>) -> Result<()> {
        instructions::update_fund_metrics::handler(ctx)
    }

    /// Collect management fees
    pub fn collect_management_fees(ctx: Context<CollectFees>) -> Result<()> {
        instructions::collect_fees::handler(ctx)
    }

    /// Close investor position (emergency)
    pub fn close_investor_position(ctx: Context<CloseInvestorPosition>) -> Result<()> {
        instructions::close_investor_position::handler(ctx)
    }

    /// Pause/unpause fund trading
    pub fn toggle_fund_status(ctx: Context<ToggleFundStatus>) -> Result<()> {
        instructions::toggle_fund_status::handler(ctx)
    }
}
