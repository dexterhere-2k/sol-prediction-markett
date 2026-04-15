use anchor_lang::prelude::*;
pub mod errors;
pub mod instructions;
pub mod state;
use state::*;
declare_id!("7RdJu59o8q4mpf9BbW4nsQrCqGohj9vSGUxyieTD4Mrh");

#[program]
pub mod prediction_market {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
