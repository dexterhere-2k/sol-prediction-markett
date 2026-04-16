use crate::{
    error::PredictionMarketError,
    state::{Market, WinningOutcome},
};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::*;

#[derive(Accounts)]
#[instruction(market_id: u64)]
pub struct ClaimWinnings<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"market", market_id.to_le_bytes().as_ref()],
        bump = market.bump,
        has_one = collateral_mint,
        has_one = collateral_vault,
    )]
    pub market: Account<'info, Market>,

    pub collateral_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub collateral_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = collateral_mint
    )]
    pub user_collateral: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub winning_outcome_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        token::mint = winning_outcome_mint
    )]
    pub user_winning_tokens: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> ClaimWinnings<'info> {
    pub fn process_claim_winnings(&mut self, amount: u64) -> Result<()> {
        // 1️⃣ Sanity Checks
        require!(
            amount > 0,
            PredictionMarketError::AmountMustBeGreaterThanZero
        );
        require!(
            self.market.is_settled,
            PredictionMarketError::MarketIsSettled
        );

        let actual_winning_mint = match self.market.winning_outcome.as_ref().unwrap() {
            WinningOutcome::OutcomeA => self.market.outcome_a_mint,
            WinningOutcome::OutcomeB => self.market.outcome_b_mint,
            WinningOutcome::Neither => return Ok(()),
        };
        require!(
            self.winning_outcome_mint.key() == actual_winning_mint,
            PredictionMarketError::InvalidWinningMint
        );

        let burn_accounts = Burn {
            mint: self.winning_outcome_mint.to_account_info(),
            from: self.user_winning_tokens.to_account_info(),
            authority: self.user.to_account_info(),
        };
        let burn_ctx = CpiContext::new(self.token_program.to_account_info(), burn_accounts);
        burn(burn_ctx, amount)?;

        let market_id_bytes = self.market.market_id.to_le_bytes();
        let bump = self.market.bump;
        let signer_seeds: &[&[&[u8]]] = &[&[b"market", market_id_bytes.as_ref(), &[bump]]];

        let transfer_accounts = TransferChecked {
            from: self.collateral_vault.to_account_info(),
            mint: self.collateral_mint.to_account_info(),
            to: self.user_collateral.to_account_info(),
            authority: self.market.to_account_info(),
        };
        let transfer_ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(),
            transfer_accounts,
            signer_seeds,
        );
        transfer_checked(transfer_ctx, amount, self.collateral_mint.decimals)?;

        self.market.total_collateral_locked = self
            .market
            .total_collateral_locked
            .checked_sub(amount)
            .ok_or(PredictionMarketError::Overflow)?;

        Ok(())
    }
}
