use anchor_lang::prelude::*;

#[account]
pub struct StakingPool {
    pub initializer: Pubkey,
    pub staking_mint: Pubkey,
    pub vault: Pubkey,
    pub reward_rate: u64,
    pub total_staked: u64,
    pub bump: u8,
}

impl StakingPool {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 8 + 8 + 8 + 1;
    // LEN:usize = discriminator + authority + staking_mint + vault + reward_rate + total_staked + bump
}
