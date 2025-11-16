use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount, Burn};

use ephemeral_rollups_sdk::anchor::delegate;
use ephemeral_rollups_sdk::cpi::DelegateConfig;

pub fn burn_lp_tokens(ctx: Context<BurnLpTokens>, params: BurnLpTokensParams) -> Result<()> {

    msg!("Burning {} LP tokens on-chain from provider", params.lp_token_burn_amount);

    let cpi_accounts = Burn {
        mint: ctx.accounts.lp_mint.to_account_info(),
        from: ctx.accounts.provider_lp_ata.to_account_info(),
        authority: ctx.accounts.provider.to_account_info()
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

    anchor_spl::token::burn(cpi_ctx, params.lp_token_burn_amount)?;

    msg!("Successfully Burned {} LP tokens on-chain", params.lp_token_burn_amount);

    let burn_lp_tokens_recept = &mut ctx.accounts.burn_lp_tokens_recept;
    burn_lp_tokens_recept.pool = params.pool;
    burn_lp_tokens_recept.liquidity_provider = ctx.accounts.provider.key();
    burn_lp_tokens_recept.lp_token_burn_amount = params.lp_token_burn_amount;
    burn_lp_tokens_recept.min_amount_a = params.min_amount_a;
    burn_lp_tokens_recept.min_amount_b = params.min_amount_b;

    msg!("Burn Lp Tokens recept generated successfully!");
    msg!("Burn Lp Tokens recept info: {:?}", burn_lp_tokens_recept);

    Ok(())
}

#[derive(Accounts)]
#[instruction(params: BurnLpTokensParams)]
pub struct BurnLpTokens<'info> {
    #[account(mut)]
    pub provider: Signer<'info>,

    #[account(
        mut,
        seeds = [b"lp_token_mint"],
        bump
    )]
    pub lp_mint: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = lp_mint,
        associated_token::authority = provider
    )]
    pub provider_lp_ata: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = provider,
        space = 8 + BurnLpTokensRecept::INIT_SPACE,
        seeds = [b"burn_lp_tokens_recept", provider.key().as_ref()],
        bump
    )]
    pub burn_lp_tokens_recept: Account<'info, BurnLpTokensRecept>,

    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,
}

#[account]
#[derive(Debug, InitSpace)]
pub struct BurnLpTokensRecept {
    pub pool: Pubkey,
    pub liquidity_provider: Pubkey,
    pub lp_token_burn_amount: u64,
    pub min_amount_a: u64,
    pub min_amount_b: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct BurnLpTokensParams {
    pub pool: Pubkey,
    pub lp_token_burn_amount: u64,
    pub min_amount_a: u64,
    pub min_amount_b: u64,
}


#[delegate]
#[derive(Accounts)]
pub struct DelegateBurnRecept<'info> {
    #[account(mut)]
    pub provider: Signer<'info>,

    #[account(
        mut,
        del,
        seeds = [b"burn_lp_tokens_recept", provider.key().as_ref()],
        bump
    )]
    pub burn_lp_token_recept: Account<'info, BurnLpTokensRecept>,
}

pub fn delegate_burn_lp_token_recept(ctx: Context<DelegateBurnRecept>, commit_frequency: u32, validator_key: Pubkey) -> Result<()> {

    let delegate_config = DelegateConfig {
        commit_frequency_ms: commit_frequency,
        validator: Some(validator_key),
    };

    let provider = ctx.accounts.provider.key();
    let seeds = &[b"burn_lp_tokens_recept", provider.as_ref()];

    ctx.accounts.delegate_burn_lp_token_recept(&ctx.accounts.provider, seeds, delegate_config)?;

    msg!("Burn tokens recept delegated successfully!");

    Ok(())
}

pub fn close_burn_receipt(ctx: Context<CloseBurnLpTokensReceipt>) -> Result<()> {
    msg!("Burn Lp tokens receipt account closed successfully!");
    Ok(())
}


#[derive(Accounts)]
pub struct CloseBurnLpTokensReceipt<'info> {
    pub provider: Signer<'info>,

    #[account(
        mut,
        seeds = [b"burn_lp_tokens_recept", provider.key().as_ref()],
        bump,
        close = provider
    )]
    pub burn_lp_token_recept: Account<'info, BurnLpTokensRecept>,

    pub system_program: Program<'info, System>,

    /// CHECK: the correct pda - this will be moved to the end in the future, meaning you can omit this unless needed
    pub escrow: UncheckedAccount<'info>,
    /// CHECK: the correct pda - this will be moved to the end in the future, meaning you can omit this unless needed
    pub escrow_auth: UncheckedAccount<'info>,
}