pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
use instructions::*;

declare_id!("9ZPWpH3A4ZfJhcyEXd6dXa1zHPFLFoHoZYWLM7JgaDES");

#[program]
pub mod day16_to_day21_staking_protocol {

    use super::*;

    pub fn initialize_stake_pool(
        ctx: Context<InitializeStakePool>,
        reward_rate: u64,
    ) -> Result<()> {
        instructions::initialize_stake_pool(ctx, reward_rate)
    }

    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        instructions::stake(ctx, amount)
    }
}
