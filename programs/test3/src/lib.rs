use anchor_lang::prelude::*;

declare_id!("71NEY2nPMiUQPt1AdsbBPPvqSCZmihFBeAM9RFMVFBYC");

#[program]
pub mod test3 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
