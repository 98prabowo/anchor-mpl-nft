use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};
use mpl_token_metadata::instructions::{
    CreateMasterEditionV3Cpi, CreateMasterEditionV3CpiAccounts,
    CreateMasterEditionV3InstructionArgs,
};

use crate::{
    constants::{CREATOR_SEED, EDITION_SEED, METADATA_SEED, MINT_AUTHORITY_SEED, MINT_SEED},
    metadata_program::MetadataProgram,
};

#[derive(Accounts)]
pub struct InitMasterEdition<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        seeds = [CREATOR_SEED],
        bump
    )]
    /// CHECK: PDA for NFT creator.
    pub creator: UncheckedAccount<'info>,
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
    /// CHECK: PDA used for mint authority only.
    pub mint_authority: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [
            METADATA_SEED,
            metadata_program.key().as_ref(),
            mint.key().as_ref(),
        ],
        bump,
        seeds::program = metadata_program.key()
    )]
    /// CHECK: PDA for token metadata, derived with Metaplex's seed format.
    pub metadata: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [
            METADATA_SEED,
            metadata_program.key().as_ref(),
            mint.key().as_ref(),
            EDITION_SEED,
        ],
        bump,
        seeds::program = metadata_program.key()
    )]
    /// CHECK: PDA for master edition, derived with Metaplex's seed format.
    pub master_edition: UncheckedAccount<'info>,
    pub rent: Sysvar<'info, Rent>,
    pub token_program: Interface<'info, TokenInterface>,
    pub metadata_program: Program<'info, MetadataProgram>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitMasterEdition<'info> {
    pub fn init_master_edition(
        &mut self,
        mint_authority_bump: u8,
        max_supply: Option<u64>,
    ) -> Result<()> {
        let mint_authority_seeds: &[&[u8]] = &[MINT_AUTHORITY_SEED, &[mint_authority_bump]];

        let rent = self.rent.to_account_info();
        let master_edition_accounts = CreateMasterEditionV3CpiAccounts {
            edition: &self.master_edition.to_account_info(),
            mint: &self.mint.to_account_info(),
            update_authority: &self.creator.to_account_info(),
            mint_authority: &self.mint_authority.to_account_info(),
            payer: &self.signer.to_account_info(),
            metadata: &self.metadata.to_account_info(),
            token_program: &self.token_program.to_account_info(),
            system_program: &self.system_program.to_account_info(),
            rent: Some(&rent),
        };

        let master_edition_args = CreateMasterEditionV3InstructionArgs { max_supply };

        let metadata_program = self.metadata_program.to_account_info();
        let master_edition_cpi = CreateMasterEditionV3Cpi::new(
            &metadata_program,
            master_edition_accounts,
            master_edition_args,
        );
        let signers_seeds: &[&[&[u8]]] = &[mint_authority_seeds];
        master_edition_cpi.invoke_signed(signers_seeds)?;

        Ok(())
    }
}
