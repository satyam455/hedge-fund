use anchor_lang::prelude::*;

#[error_code]
pub enum HedgeFundError {
    #[msg("Fund name is too long (max 50 characters)")]
    FundNameTooLong,

    #[msg("Management fee exceeds maximum (10%)")]
    ManagementFeeTooHigh,

    #[msg("Performance fee exceeds maximum (30%)")]
    PerformanceFeeTooHigh,

    #[msg("Deposit amount is below minimum required")]
    DepositBelowMinimum,

    #[msg("Fund has reached maximum number of investors")]
    MaxInvestorsReached,

    #[msg("Insufficient shares for withdrawal")]
    InsufficientShares,

    #[msg("Fund is currently paused")]
    FundPaused,

    #[msg("Only fund manager can perform this action")]
    UnauthorizedManager,

    #[msg("Slippage tolerance exceeded")]
    SlippageExceeded,

    #[msg("Invalid token account")]
    InvalidTokenAccount,

    #[msg("Arithmetic overflow")]
    MathOverflow,

    #[msg("Investor position not found")]
    InvestorNotFound,

    #[msg("Cannot withdraw - fund is locked")]
    FundLocked,

    #[msg("Invalid Jupiter program ID")]
    InvalidJupiterProgram,

    #[msg("Insufficient liquidity in fund")]
    InsufficientLiquidity,
}
