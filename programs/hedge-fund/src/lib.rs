use anchor_lang::prelude::*;

declare_id!("EVt7fqfahkpCDPVjgHK3A3AGJn61ghLNdZ36VCTwwSe5");

#[program]
pub mod hedge_fund {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize_Fund<'info> {}
