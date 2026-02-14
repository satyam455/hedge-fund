use anchor_lang::prelude::*;

#[account]
pub struct Fund {
    pub manager: Pubkey,
    pub name: String,
    pub management_fee_bps: u16,
    pub performance_fee_bps: u16,
    pub min_deposit: u64,
    pub max_investors: u16,
    pub current_investors: u16,
    pub total_value_locked: u64,
    pub total_shares: u64,
    pub created_at: i64,
    pub last_fee_collection: i64,
    pub is_active: bool,
    pub high_water_mark: u64,
    pub vault_bump: u8,
    pub bump: u8,
}


impl Fund {
    pub const LEN: usize = 8 + 
    32 + // manager
    (4 + 50) + // name and max 50 chars
    2 + // management_fee_bps
    2 + // performance_fee_bps
    8 + // min_deposit
    2 + // max_investors
    2 + // current_investors
    8 + // total_value_locked
    8 + // total_shares
    8 + // created_at
    8 + // last_fee_collection
    1 + // is_active
    8 + // high_water_mark
    1 + // vault_bump
    1; // bump


    pub fn initialize(
        &mut self,
        manager: Pubkey,
        name: String,
        management_fee_bps: u16,
        performance_fee_bps: u16,
        min_deposit: u64,
        max_investors: u16,
        vault_bump: u8,
        bump: u8,
    ) {
        self.manager = manager;
        self.name = name;
        self.management_fee_bps = management_fee_bps;
        self.performance_fee_bps = performance_fee_bps;
        self.min_deposit = min_deposit;
        self.max_investors = max_investors;
        self.current_investors = 0;
        self.total_value_locked = 0;
        self.total_shares = 0;
        self.created_at = Clock::get().unwrap().unix_timestamp;
        self.last_fee_collection = Clock::get().unwrap().unix_timestamp;
        self.is_active = true;
        self.high_water_mark = 0;
        self.vault_bump = vault_bump;
        self.bump = bump;
    }

    pub fn calculate_shares_for_deposit(&self, deposit_amount: u64) -> Result<u64> {
        if self.total_shares == 0 {
            Ok(deposit_amount)
        } else {
            let shares = (deposit_amount as u128)
            .checked_mul(self.total_shares as u128)
            .ok_or(ProgramError::ArithmeticOverflow)?
            .checked_div(self.total_value_locked as u128)
            .ok_or(ProgramError::ArithmeticOverflow)?;

        Ok(shares as u64)
        }
    }

    pub fn calculate_withdrawal_amount(&self, shares: u64) -> Result<u64> {

        let amount = (shares as u128)
        .checked_mul(self.total_value_locked as u128)
        .ok_or(ProgramError::ArithmeticOverflow)?
        .checked_div(self.total_shares as u128)
        .ok_or(ProgramError::ArithmeticOverflow)?;

    Ok(amount as u64)
    }

}