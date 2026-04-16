use crate::{error::PredictionMarketError, state::*};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

#[derive(Accounts)]
#[instruction(market_id:u64)]
pub struct InitMarket<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    pub collateral_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer=authority,
        token::mint=collateral_mint,
        token::authority=market,
        seeds=[b"vault",market_id.to_le_bytes().as_ref()],
        bump
    )]
    pub collateral_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init,
        payer=authority,
        space=8+Market::INIT_SPACE,
        seeds=[b"market",market_id.to_le_bytes().as_ref()],
        bump
    )]
    pub market: Account<'info, Market>,

    #[account(
        init,
        payer=authority,
        mint::decimals=6,
        mint::authority=market,
        seeds=[b"outcome_a",market_id.to_le_bytes().as_ref()],
        bump
    )]
    pub outcome_a_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer=authority,
        mint::decimals=6,
        mint::authority=market,
        seeds=[b"outcome_b",market_id.to_le_bytes().as_ref()],
        bump
    )]
    pub outcome_b_mint: InterfaceAccount<'info, Mint>,
    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> InitMarket<'info> {
    pub fn process_init_market(
        &mut self,
        market_id: u64,
        settlement_deadline: i64,
        bump: u8,
    ) -> Result<()> {
        let market = &mut self.market;
        require!(
            settlement_deadline > Clock::get()?.unix_timestamp,
            PredictionMarketError::MarketHasExpired
        );
        market.authority = self.authority.key();
        market.market_id = market_id;
        market.settlement_deadline = settlement_deadline;
        market.is_settled = false;
        market.winning_outcome = None;
        market.total_collateral_locked = 0;
        market.outcome_a_mint = self.outcome_a_mint.key();
        market.outcome_b_mint = self.outcome_b_mint.key();
        market.collateral_mint = self.collateral_mint.key();
        market.collateral_vault = self.collateral_vault.key();
        market.bump = bump;
        Ok(())
    }
}
