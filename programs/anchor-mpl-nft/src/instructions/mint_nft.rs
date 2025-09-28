use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{mint_to, MintTo},
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::constants::{MINT_AUTHORITY_SEED, MINT_SEED};

#[derive(Accounts)]
pub struct MintNft<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [MINT_SEED],
        bump,
        mint::authority = mint_authority.key(),
        mint::freeze_authority = mint_authority.key()
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        seeds = [MINT_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA used for signing authority only
    pub mint_authority: UncheckedAccount<'info>,
    #[account(
        init_if_needed,
        payer = signer,
        associated_token::mint = mint,
        associated_token::authority = signer,
        associated_token::token_program = token_program
    )]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> MintNft<'info> {
    pub fn mint_nft(&mut self, mint_authority_bump: u8) -> Result<()> {
        let mint_authority_seeds: &[&[u8]] = &[MINT_AUTHORITY_SEED, &[mint_authority_bump]];

        let token_program = self.token_program.to_account_info();

        let accounts = MintTo {
            mint: self.mint.to_account_info(),
            to: self.token_account.to_account_info(),
            authority: self.mint_authority.to_account_info(),
        };

        let signer_seeds: &[&[&[u8]]] = &[mint_authority_seeds];
        let mint_to_ctx = CpiContext::new(token_program, accounts).with_signer(signer_seeds);
        mint_to(mint_to_ctx, 1)?;

        Ok(())
    }
}
