use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::state::staking_pool::StakingPool;

pub fn initialize_stake_pool(ctx: Context<InitializeStakePool>, reward_rate: u64) -> Result<()> {
    let pool = &mut ctx.accounts.staking_pool;

    pool.initializer = ctx.accounts.initializer.key();
    pool.staking_mint = ctx.accounts.staking_mint.key();
    pool.vault = ctx.accounts.vault.key();
    pool.reward_rate = reward_rate;
    pool.total_staked = 0;
    pool.bump = ctx.bumps.staking_pool;

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeStakePool<'info> {
    #[account(
        init,
        payer = initializer,
        space = StakingPool::LEN,
        seeds = [b"staking_pool", staking_mint.key().as_ref()],
        bump
    )]
    pub staking_pool: Account<'info, StakingPool>,

    #[account(
        init,
        payer = initializer,
        token::mint = staking_mint,
        token::authority = staking_pool
    )]
    pub vault: Account<'info, TokenAccount>,

    pub staking_mint: Account<'info, Mint>,

    #[account(mut)]
    pub initializer: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}
