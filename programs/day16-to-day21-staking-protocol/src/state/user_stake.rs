use anchor_lang::prelude::*;

#[account]
pub struct UserStake {
    pub owner: Pubkey,
    pub staking_pool: Pubkey,
    pub amount: u64,
    pub last_stake_timestamp: i64,
    pub reward_debt: u64, // Since this project is a prototype of staking contract i'm using smaller value, but usually should be using u128
}

impl UserStake {
    pub const LEN: usize = 8 + 32 + 32 + 8 + 8 + 8;
}
