use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount, Transfer, transfer};

use ephemeral_rollups_sdk::anchor::delegate;
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use anchor_lang::Discriminator;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct RemoveLiquidityOnchain<'info> {
    #[account()]
    pub provider: AccountInfo<'info>,

    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,

    #[account(
        mut,
        mint::authority = transfer_authority,
        mint::freeze_authority = transfer_authority,
        mint::decimals = 6,
        seeds = [b"lp_token_mint"],
        bump
    )]
    pub lp_mint: Account<'info, Mint>,

    #[account(
        seeds = [b"transfer_authority"],
        bump,
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [b"token_account_a", mint_a.key().as_ref()],
        bump,
        token::mint = mint_a,
        token::authority = transfer_authority
    )]
    pub token_vault_a: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"token_account_b", mint_b.key().as_ref()],
        bump,
        token::mint = mint_b,
        token::authority = transfer_authority
    )]
    pub token_vault_b: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = provider
    )]
    pub provider_token_a_ata: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = provider
    )]
    pub provider_token_b_ata: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = lp_mint,
        associated_token::authority = provider
    )]
    pub provider_token_lp_ata: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Clone, AnchorDeserialize, AnchorSerialize)]
pub struct RemoveLiquidityParams {
    pub lp_tokens_to_burn: u64,
    pub min_amount_a: u64,
    pub min_amount_b: u64,
    pub pool: Pubkey
}

pub fn remove_liquidity_on_chain(ctx: Context<RemoveLiquidityOnchain>, params: RemoveLiquidityParams) -> Result<()> {

    require!(params.lp_tokens_to_burn > 0, ErrorCode::InvalidAmount);
    require!(params.min_amount_a > 0, ErrorCode::InvalidAmount);
    require!(params.min_amount_b > 0, ErrorCode::InvalidAmount);

    require!(
        ctx.accounts.provider_token_lp_ata.amount >= params.lp_tokens_to_burn,
        ErrorCode::InsufficientLpTokens
    );

    let total_lp_supply = ctx.accounts.lp_mint.supply;
    require!(total_lp_supply > 0, ErrorCode::InvalidPoolState);

    let amount_a_to_withdraw = (params.lp_tokens_to_burn as u128)
        .checked_mul(ctx.accounts.token_vault_a.amount as u128)
        .ok_or(ErrorCode::MathOverflow)?
        .checked_div(total_lp_supply as u128)
        .ok_or(ErrorCode::MathOverflow)? as u64;

    let amount_b_to_withdraw = (params.lp_tokens_to_burn as u128)
        .checked_mul(ctx.accounts.token_vault_b.amount as u128)
        .ok_or(ErrorCode::MathOverflow)?
        .checked_div(total_lp_supply as u128)
        .ok_or(ErrorCode::MathOverflow)? as u64;

    require!(
        amount_a_to_withdraw >= params.min_amount_a,
        ErrorCode::SlippageExceeded
    );

    require!(
        amount_b_to_withdraw >= params.min_amount_b,
        ErrorCode::SlippageExceeded
    );

    require!(
        ctx.accounts.token_vault_a.amount >= amount_a_to_withdraw,
        ErrorCode::InsufficientVaultBalance
    );
    require!(
        ctx.accounts.token_vault_b.amount >= amount_b_to_withdraw,
        ErrorCode::InsufficientVaultBalance
    );    

    let authority_seeds: &[&[&[u8]]] = &[
        &[
            b"transfer_authority",
            &[ctx.bumps.transfer_authority]
        ]
    ];

    let cpi_program = ctx.accounts.token_program.to_account_info();

    let cpi_accounts_token_a = Transfer {
        from: ctx.accounts.token_vault_a.to_account_info(),
        to: ctx.accounts.provider_token_a_ata.to_account_info(),
        authority: ctx.accounts.transfer_authority.to_account_info()
    };

    let cpi_context_a = CpiContext::new_with_signer(cpi_program.clone(), cpi_accounts_token_a, authority_seeds);

    transfer(cpi_context_a, amount_a_to_withdraw)?;
    msg!("Transferred {} of Token A from Vault to Provider", amount_a_to_withdraw);

    let cpi_accounts_b = Transfer {
        from: ctx.accounts.token_vault_b.to_account_info(),
        to: ctx.accounts.provider_token_b_ata.to_account_info(),
        authority: ctx.accounts.transfer_authority.to_account_info()
    };

    let cpi_context_b = CpiContext::new_with_signer(cpi_program, cpi_accounts_b, authority_seeds);

    transfer(cpi_context_b, amount_b_to_withdraw)?;
    msg!("Transferred {} of Token B from Vault to Provider", amount_a_to_withdraw);

    msg!("Liquidity removal on-chain successful!");
    Ok(())
}