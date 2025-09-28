use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};
use mpl_token_metadata::{
    instructions::{
        CreateMetadataAccountV3Cpi, CreateMetadataAccountV3CpiAccounts,
        CreateMetadataAccountV3InstructionArgs,
    },
    types::{Creator, DataV2},
    MAX_NAME_LENGTH, MAX_SYMBOL_LENGTH, MAX_URI_LENGTH,
};

use crate::{
    constants::{CREATOR_SEED, METADATA_SEED, MINT_AUTHORITY_SEED, MINT_SEED}, 
    error::NftError,
    metadata_program::MetadataProgram
};

#[derive(Accounts)]
pub struct InitNft<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        seeds = [CREATOR_SEED],
        bump
    )]
    /// CHECK: PDA for NFT creator.
    pub creator: UncheckedAccount<'info>,
    #[account(
        init,
        payer = signer,
        seeds = [MINT_SEED],
        bump,
        mint::decimals = 0,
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
        mut,
        seeds = [
            METADATA_SEED,
            metadata_program.key().as_ref(),
            mint.key().as_ref(),
        ],
        bump,
        seeds::program = metadata_program.key()
    )]
    /// CHECK: PDA for token metadata, derived with Metaplex's seed format
    pub metadata: UncheckedAccount<'info>,
    pub rent: Sysvar<'info, Rent>,
    pub token_program: Interface<'info, TokenInterface>,
    pub metadata_program: Program<'info, MetadataProgram>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitNft<'info> {
    pub fn init_nft(&mut self, args: InitNftArgs) -> Result<()> {
        require!(args.name.len() <= MAX_NAME_LENGTH, NftError::NameTooLong);

        require!(
            args.symbol.len() <= MAX_SYMBOL_LENGTH,
            NftError::SymbolTooLong
        );

        require!(args.uri.len() <= MAX_URI_LENGTH, NftError::UriTooLong);

        require!(
            args.seller_fee_basis_points <= 10_000,
            NftError::InvalidSellerFee
        );

        require_keys_eq!(
            *self.metadata.owner,
            self.metadata_program.key(),
            NftError::InvalidMetadataAccount
        );

        require!(
            self.metadata.data_is_empty(),
            NftError::MetadataAlreadyExist
        );

        let creator_seeds: &[&[u8]] = &[CREATOR_SEED, &[args.creator_bump]];
        let mint_authority_seeds: &[&[u8]] = &[MINT_AUTHORITY_SEED, &[args.mint_authority_bump]];

        let rent = self.rent.to_account_info();
        let metadata_accounts = CreateMetadataAccountV3CpiAccounts {
            metadata: &self.metadata.to_account_info(),
            mint: &self.mint.to_account_info(),
            mint_authority: &self.mint_authority.to_account_info(),
            payer: &self.signer.to_account_info(),
            update_authority: (&self.creator.to_account_info(), true),
            system_program: &self.system_program.to_account_info(),
            rent: Some(&rent),
        };

        let creators = vec![Creator {
            address: self.creator.key(),
            verified: true,
            share: 100,
        }];

        let data = DataV2 {
            name: args.name,
            symbol: args.symbol,
            uri: args.uri,
            seller_fee_basis_points: args.seller_fee_basis_points,
            creators: Some(creators),
            collection: None,
            uses: None,
        };

        let metadata_args = CreateMetadataAccountV3InstructionArgs {
            data,
            is_mutable: true,
            collection_details: None,
        };

        let metadata_program = self.metadata_program.to_account_info();
        let metadata_cpi =
            CreateMetadataAccountV3Cpi::new(&metadata_program, metadata_accounts, metadata_args);
        metadata_cpi.invoke_signed(&[mint_authority_seeds, creator_seeds])?;

        Ok(())
    }
}

pub struct InitNftArgs {
    pub creator_bump: u8,
    pub mint_authority_bump: u8,
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub seller_fee_basis_points: u16,
}
