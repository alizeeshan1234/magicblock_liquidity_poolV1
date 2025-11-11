use anchor_lang::prelude::*;

use crate::state::liquidity_provider::{LiquidityPoolInfo, LiquidityProvider};
use crate::state::pool::Pool;
use crate::instructions::burn_lp_tokens_onchain::BurnLpTokensRecept;
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct RemoveLiquidityER<'info> {
    #[account(mut)]
    pub provider: Signer<'info>,

    #[account(
        mut,
        seeds = [b"liquidity_provider_account_info", provider.key().as_ref()],
        bump = liquidity_provider.bump
    )]
    pub liquidity_provider: Account<'info, LiquidityProvider>,

    #[account(
        mut,
        seeds = [b"pool", pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        seeds = [b"burn_lp_tokens_recept", provider.key().as_ref()],
        bump
    )]
    pub burn_lp_tokens_recept: Account<'info, BurnLpTokensRecept>,

    pub system_program: Program<'info, System>,
}

pub fn remove_liquidity_er(ctx: Context<RemoveLiquidityER>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let liquidity_provider = &mut ctx.accounts.liquidity_provider;
    let receipt = &ctx.accounts.burn_lp_tokens_recept;

    require!(pool.status.is_active, ErrorCode::PoolNotActive);
    require!(!pool.status.is_paused, ErrorCode::PoolPaused);

    require!(receipt.pool == pool.key(), ErrorCode::InvalidPool);
    require!(receipt.liquidity_provider == ctx.accounts.provider.key(), ErrorCode::UnauthorizedProvider);

    msg!("Removing liquidity in ER (state only)...");
    msg!("Processing receipt for {} LP tokens", receipt.lp_token_burn_amount);

    let reserve_a = pool.reserve_a;
    let reserve_b = pool.reserve_b;
    let total_lp_supply = pool.total_lp_supply;

    require!(total_lp_supply > 0, ErrorCode::InsufficientLpSupply);
    require!(receipt.lp_token_burn_amount > 0, ErrorCode::InvalidAmount);
    require!(receipt.lp_token_burn_amount <= total_lp_supply, ErrorCode::InsufficientLpTokens);

    let amount_a = (receipt.lp_token_burn_amount as u128)
        .checked_mul(reserve_a as u128)
        .ok_or(ErrorCode::MathOverflow)?
        .checked_div(total_lp_supply as u128)
        .ok_or(ErrorCode::MathOverflow)? as u64;

    let amount_b = (receipt.lp_token_burn_amount as u128)
        .checked_mul(reserve_b as u128)
        .ok_or(ErrorCode::MathOverflow)?
        .checked_div(total_lp_supply as u128)
        .ok_or(ErrorCode::MathOverflow)? as u64;

    require!(amount_a >= receipt.min_amount_a, ErrorCode::SlippageExceeded);
    require!(amount_b >= receipt.min_amount_b, ErrorCode::SlippageExceeded);

    pool.reserve_a = pool.reserve_a
        .checked_sub(amount_a)
        .ok_or(ErrorCode::InsufficientReserves)?;

    pool.reserve_b = pool.reserve_b
        .checked_sub(amount_b)
        .ok_or(ErrorCode::InsufficientReserves)?;

    pool.total_lp_supply = pool.total_lp_supply
        .checked_sub(receipt.lp_token_burn_amount)
        .ok_or(ErrorCode::MathOverflow)?;

    update_liquidity_provider_remove(
        liquidity_provider,
        pool.key(),
        amount_a + amount_b,
        receipt.lp_token_burn_amount,
    )?;

    pool.updated_at = Clock::get()?.unix_timestamp;

    msg!("Liquidity removed in ER: {} LP tokens burned", receipt.lp_token_burn_amount);
    msg!("Withdrawn: A={}, B={}", amount_a, amount_b);
    msg!("New reserves: A={}, B={}", pool.reserve_a, pool.reserve_b);

    Ok(())
}

fn update_liquidity_provider_remove(
    provider: &mut LiquidityProvider,
    pool_key: Pubkey,
    liquidity_amount: u64,
    lp_tokens: u64,
) -> Result<()> {
    let mut found_index: Option<usize> = None;

    for (i, pool_info) in provider.liquidity_pools_info.iter().enumerate() {
        if pool_info.pool == pool_key {
            found_index = Some(i);
            break;
        }
    }

    let index = found_index.ok_or(ErrorCode::PoolNotFound)?;

    require!(
        provider.liquidity_pools_info[index].lp_tokens >= lp_tokens,
        ErrorCode::InsufficientLpTokens
    );

    provider.liquidity_pools_info[index].liquidity_amount = provider.liquidity_pools_info[index]
        .liquidity_amount
        .checked_sub(liquidity_amount)
        .ok_or(ErrorCode::MathOverflow)?;
    
    provider.liquidity_pools_info[index].lp_tokens = provider.liquidity_pools_info[index]
        .lp_tokens
        .checked_sub(lp_tokens)
        .ok_or(ErrorCode::MathOverflow)?;

    if provider.liquidity_pools_info[index].lp_tokens == 0 {
        provider.liquidity_pools_info[index] = LiquidityPoolInfo::default();
    }

    provider.total_liquidity_provided = provider.total_liquidity_provided
        .checked_sub(liquidity_amount)
        .ok_or(ErrorCode::MathOverflow)?;
        
    provider.total_lp_tokens = provider.total_lp_tokens
        .checked_sub(lp_tokens)
        .ok_or(ErrorCode::MathOverflow)?;

    Ok(())
}