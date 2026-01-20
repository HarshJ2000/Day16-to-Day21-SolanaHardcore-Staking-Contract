use anchor_lang::prelude::*;

use crate::state::staking_pool::StakingPool;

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

    pub initializer: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}
