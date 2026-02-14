use anchor_lang::prelude::*;

#[account]
pub struct InvestorPosition {
    pub investor: Pubkey,
    pub fund: Pubkey,
    pub shares: u64,
    pub initial_deposit: u64,
    pub deposited_at: i64,
    pub last_withdrawal: i64,
    pub bump: u8,
}

impl InvestorPosition {
    pub const LEN: usize = 8 + 32 + 32 + 8 + 8 + 8 + 8 + 1;

    pub fn initialize(
        &mut self,
        investor: Pubkey,
        fund: Pubkey,
        shares: u64,
        deposit_amount: u64,
        bump: u8,
    ) {
        self.investor = investor;
        self.fund = fund;
        self.shares = shares;
        self.initial_deposit = deposit_amount;
        self.deposited_at = Clock::get().unwrap().unix_timestamp;
        self.last_withdrawal = 0;
        self.bump = bump;
    }
}
