use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount, Burn};

#[derive(Accounts)]
pub struct BurnLpTokens<'info> {
    #[account(mut)]
    pub provider: AccountInfo<'info>,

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

    pub token_program: Program<'info, Token>,

    /// CHECK: the correct pda - this will be moved to the end in the future, meaning you can omit this unless needed
    pub escrow: UncheckedAccount<'info>,
    /// CHECK: the correct pda - this will be moved to the end in the future, meaning you can omit this unless needed
    pub escrow_auth: UncheckedAccount<'info>,
}

pub fn burn_lp_tokens(ctx: Context<BurnLpTokens>, burn_amount: u64) -> Result<()> {

    // msg!("Burning {} LP tokens on-chain from provider", burn_amount);

    // let cpi_accounts = Burn {
    //     mint: ctx.accounts.lp_mint.to_account_info(),
    //     from: ctx.accounts.provider_lp_ata.to_account_info(),
    //     authority: ctx.accounts.provider.to_account_info()
    // };

    // let cpi_program = ctx.accounts.token_program.to_account_info();
    // let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

    // anchor_spl::token::burn(cpi_ctx, burn_amount)?;

    // msg!("Successfully Burned {} LP tokens on-chain", burn_amount);

    msg!("Hello World!");

    Ok(())
}