use anchor_lang::prelude::*;

//
#[error_code]
pub enum PredictionMarketError {
    #[msg("Market is already settled")]
    MarketIsSettled,
    #[msg("Market has expired")]
    MarketHasExpired,
    #[msg("Amount must be greater than zero")]
    AmountMustBeGreaterThanZero,
    #[msg("Overflow")]
    Overflow,
    #[msg("Invalid winning mint")]
    InvalidWinningMint,
}
