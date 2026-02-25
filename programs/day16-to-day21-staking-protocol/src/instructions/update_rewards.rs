use anchor_lang::prelude::*;

use crate::state::{staking_pool::StakingPool, user_stake::UserStake};

pub fn update_rewards(user: &mut Account<UserStake>, pool: &Account<StakingPool>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;

    // Check if the user amount is already zero, if yes then just update timestamp
    if user.amount == 0 {
        user.last_stake_timestamp = now;
        return Ok(());
    }

    let time_elapsed = now.checked_sub(user.last_stake_timestamp).unwrap_or(0);

    let pending_reward = user
        .amount
        .checked_mul(pool.reward_rate)
        .unwrap()
        .checked_mul(time_elapsed as u64)
        .unwrap();

    user.reward_debt += pending_reward;
    user.last_stake_timestamp = now;

    Ok(())
}
