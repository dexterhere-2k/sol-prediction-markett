use crate::error::PredictionMarketError;
use crate::state::Market;
use anchor_lang::prelude::*;
use anchor_spl::token_interface::*;

#[derive(Accounts)]
pub struct MergeToken<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [
            b"market",
            market.market_id.to_le_bytes().as_ref(),
        ],
        bump = market.bump,
        has_one = collateral_mint,
        has_one = collateral_vault,
        has_one = outcome_a_mint,
        has_one = outcome_b_mint,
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

impl<'info> MergeToken<'info> {
    pub fn merge(&mut self, amount: u64) -> Result<()> {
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

        let burn_a_accounts = Burn {
            mint: self.outcome_a_mint.to_account_info(),
            from: self.user_outcome_a.to_account_info(),
            authority: self.authority.to_account_info(),
        };
        let burn_a_ctx = CpiContext::new(self.token_program.to_account_info(), burn_a_accounts);
        burn(burn_a_ctx, amount)?;

        let burn_b_accounts = Burn {
            mint: self.outcome_b_mint.to_account_info(),
            from: self.user_outcome_b.to_account_info(),
            authority: self.authority.to_account_info(),
        };
        let burn_b_ctx = CpiContext::new(self.token_program.to_account_info(), burn_b_accounts);
        burn(burn_b_ctx, amount)?;

        let market_id_bytes = self.market.market_id.to_le_bytes();
        let bump = self.market.bump;
        let signer_seeds: &[&[&[u8]]] = &[&[b"market", market_id_bytes.as_ref(), &[bump]]];

        let transfer_accounts = TransferChecked {
            from: self.collateral_vault.to_account_info(),
            mint: self.collateral_mint.to_account_info(),
            to: self.user_collateral.to_account_info(),
            authority: self.market.to_account_info(), // The PDA is the authority here!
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
