use crate::error::PredictionMarketError;

use crate::state::Market;
use anchor_lang::prelude::*;

use anchor_spl::token_interface::*;
#[derive(Accounts)]
#[instruction(market_id: u64)]
pub struct SplitToken<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds=[b"market", market_id.to_le_bytes().as_ref()],
        // constraint=market.market_id==market_id
        has_one = collateral_mint,
        has_one = collateral_vault,
        has_one = outcome_a_mint,
        has_one = outcome_b_mint,
        bump=market.bump,
    )]
    pub market: Account<'info, Market>,
    pub collateral_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub collateral_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub outcome_a_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub outcome_b_mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = collateral_mint,
    )]
    pub user_collateral: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = outcome_a_mint,
    )]
    pub user_outcome_a: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = outcome_b_mint,
    )]
    pub user_outcome_b: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> SplitToken<'info> {
    pub fn split(&mut self, amount: u64) -> Result<()> {
        require!(
            amount > 0,
            PredictionMarketError::AmountMustBeGreaterThanZero
        );
        require!(
            !self.market.is_settled,
            PredictionMarketError::MarketIsSettled
        );
        require!(
            Clock::get()?.unix_timestamp <= self.market.settlement_deadline,
            PredictionMarketError::MarketHasExpired
        );
        let transfer_cpi_account = TransferChecked {
            from: self.user_collateral.to_account_info(),
            to: self.collateral_vault.to_account_info(),
            mint: self.collateral_mint.to_account_info(),
            authority: self.authority.to_account_info(),
        };
        let transfer_cpi_ctx =
            CpiContext::new(self.token_program.to_account_info(), transfer_cpi_account);
        transfer_checked(transfer_cpi_ctx, amount, self.collateral_mint.decimals)?;
        let market_id_bytes = self.market.market_id.to_le_bytes();
        let bump = self.market.bump;
        let signer_seeds: &[&[&[u8]]] = &[&[b"market", market_id_bytes.as_ref(), &[bump]]];
        let mint_a_cpi_accounts = MintTo {
            mint: self.outcome_a_mint.to_account_info(),
            to: self.user_outcome_a.to_account_info(),
            authority: self.market.to_account_info(),
        };
        let mint_a_cpi_ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(),
            mint_a_cpi_accounts,
            signer_seeds,
        );
        mint_to(mint_a_cpi_ctx, amount)?;
        let mint_b_cpi_accounts = MintTo {
            mint: self.outcome_b_mint.to_account_info(),
            to: self.user_outcome_b.to_account_info(),
            authority: self.market.to_account_info(),
        };
        let mint_b_cpi_ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(),
            mint_b_cpi_accounts,
            signer_seeds,
        );
        mint_to(mint_b_cpi_ctx, amount)?;

        self.market.total_collateral_locked = self
            .market
            .total_collateral_locked
            .checked_add(amount)
            .ok_or(PredictionMarketError::Overflow)?;

        Ok(())
    }
}
