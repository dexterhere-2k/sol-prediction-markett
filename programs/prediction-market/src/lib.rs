use anchor_lang::prelude::*;
pub mod error;
pub mod instructions;
pub mod state;
pub use instructions::*;
pub use state::*;
declare_id!("7RdJu59o8q4mpf9BbW4nsQrCqGohj9vSGUxyieTD4Mrh");

#[program]
pub mod prediction_market {
    // use crate::init_market::__cpi_client_accounts_init_market::InitMarket;

    use super::*;

    pub fn initialize(
        ctx: Context<InitMarket>,
        settlement_time: i64,
        market_id: u64,
    ) -> Result<()> {
        ctx.accounts
            .process_init_market(market_id, settlement_time, ctx.bumps.market)?;

        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
    pub fn split_token(ctx: Context<SplitToken>, amount: u64) -> Result<()> {
        ctx.accounts.split(amount)?;
        Ok(())
    }
    pub fn merge_token(ctx: Context<MergeToken>, amount: u64) -> Result<()> {
        ctx.accounts.merge(amount)?;
        Ok(())
    }

    pub fn settle_market(
        ctx: Context<SettleMarket>,
        winning_outcome: WinningOutcome,
    ) -> Result<()> {
        ctx.accounts.process_settle(winning_outcome)?;
        Ok(())
    }

    pub fn claim_winnings(ctx: Context<ClaimWinnings>, amount: u64) -> Result<()> {
        ctx.accounts.process_claim_winnings(amount)?;
        Ok(())
    }
}
