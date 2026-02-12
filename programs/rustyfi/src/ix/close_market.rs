use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount, CloseAccount, close_account};

use crate::state::Market;
use crate::events::MarketClosed;

#[derive(Accounts)]
pub struct CloseMarket<'info> {
    #[account(
        mut,
        has_one = authority,
        has_one = base_vault,
        has_one = quote_vault,
        close = authority,
        seeds = [b"market", authority.key().as_ref(), market.base_mint.as_ref(), market.quote_mint.as_ref()],
        bump = market.bumps.market,
    )]
    pub market: Account<'info, Market>,

    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"base_vault", market.key().as_ref()],
        bump = market.bumps.base_vault,
    )]
    pub base_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"quote_vault", market.key().as_ref()],
        bump = market.bumps.quote_vault,
    )]
    pub quote_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn close_market(ctx: Context<CloseMarket>) -> Result<()> {
    // Ensure vaults are empty before closing
    require!(
        ctx.accounts.base_vault.amount == 0,
        ErrorCode::VaultNotEmpty
    );
    require!(
        ctx.accounts.quote_vault.amount == 0,
        ErrorCode::VaultNotEmpty
    );

    let market_key = ctx.accounts.market.key();

    // Close base vault — transfer rent SOL to authority
    let seeds = &[
        b"market".as_ref(),
        ctx.accounts.market.authority.as_ref(),
        ctx.accounts.market.base_mint.as_ref(),
        ctx.accounts.market.quote_mint.as_ref(),
        &[ctx.accounts.market.bumps.market],
    ];
    let signer_seeds = &[&seeds[..]];

    close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        CloseAccount {
            account: ctx.accounts.base_vault.to_account_info(),
            destination: ctx.accounts.authority.to_account_info(),
            authority: ctx.accounts.market.to_account_info(),
        },
        signer_seeds,
    ))?;

    // Close quote vault
    close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        CloseAccount {
            account: ctx.accounts.quote_vault.to_account_info(),
            destination: ctx.accounts.authority.to_account_info(),
            authority: ctx.accounts.market.to_account_info(),
        },
        signer_seeds,
    ))?;

    emit!(MarketClosed {
        market: market_key,
        authority: ctx.accounts.authority.key(),
    });

    // Market account itself is closed via `close = authority` constraint
    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Token vaults must be empty before closing the market")]
    VaultNotEmpty,
}
