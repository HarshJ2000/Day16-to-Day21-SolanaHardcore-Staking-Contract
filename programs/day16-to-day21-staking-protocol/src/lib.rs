use anchor_lang::prelude::*;

declare_id!("9ZPWpH3A4ZfJhcyEXd6dXa1zHPFLFoHoZYWLM7JgaDES");

#[program]
pub mod day16_to_day21_staking_protocol {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
