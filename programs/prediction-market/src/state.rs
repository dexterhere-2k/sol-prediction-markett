use anchor_lang::prelude::*;
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq)]
pub enum WinningOutcome {
    OutcomeA,
    OutcomeB,
    Neither,
}

#[derive(Accounts)]
pub struct Market {
    pub authority: Pubkey,
    pub market_id: u32,
    pub settlement_deadline: i64,
    pub is_settled: bool,
    pub winning_outcome: WinningOutcome,
    pub total_collateral_locked: u64,
    pub outcome_a_mint: Pubkey,
    pub outcome_b_mint: Pubkey,
    pub collateral_mint: Pubkey,
    pub collateral_vault: Pubkey,
    pub bump: u8,
}
