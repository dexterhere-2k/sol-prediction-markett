use crate::state::*;
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, Token, TokenAccount};

#[derive(Accounts)]
#[instrcution(market_id)]
pub struct InitMarket<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    pub collateral_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer=authority,
        token::mint=collateral_mint,
        token::authority=authority,
        seeds=[b"vault",market_id.to_bytes().as_ref()],
        bump
    )]
    pub collateral_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init,
        payer=authority,
        space=8+MARKET::INIT_SPACE,
        seeds=[b"market",market_id.to_bytes().as_ref()],
        bump
    )]
    pub market: Account<'info, Market>,
}

pub fn init_market(ctx: Context<InitMarket>) {
    let market = &mut ctx.account.market;
}
