use crate::{
    error::PredictionMarketError,
    program::PredictionMarket,
    state::{Market, WinningOutcome},
};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(market_id: u64)]
pub struct SettleMarket<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"market", market_id.to_le_bytes().as_ref()],
        bump = market.bump,
        // 🚨 SECURITY: This ensures the person signing is the market creator!
        has_one = authority,
    )]
    pub market: Account<'info, Market>,
}

impl<'info> SettleMarket<'info> {
    pub fn process_settle(&mut self, winning_outcome: WinningOutcome) -> Result<()> {
        require!(
            !self.market.is_settled,
            PredictionMarketError::MarketIsSettled
        );

        self.market.is_settled = true;
        self.market.winning_outcome = Some(winning_outcome);

        Ok(())
    }
}
