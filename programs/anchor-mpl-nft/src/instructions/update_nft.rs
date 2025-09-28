use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;
use mpl_token_metadata::{
    accounts::Metadata,
    instructions::{
        UpdateMetadataAccountV2Cpi, UpdateMetadataAccountV2CpiAccounts,
        UpdateMetadataAccountV2InstructionArgs,
    },
    types::DataV2,
    MAX_NAME_LENGTH, MAX_SYMBOL_LENGTH, MAX_URI_LENGTH,
};

use crate::{
    constants::{CREATOR_SEED, METADATA_SEED, MINT_AUTHORITY_SEED, MINT_SEED},
    error::NftError,
    metadata_program::MetadataProgram,
};

#[derive(Accounts)]
pub struct UpdateNft<'info> {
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
        mint::freeze_authority = mint_authority.key(),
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
    pub metadata_program: Program<'info, MetadataProgram>,
}

impl<'info> UpdateNft<'info> {
    pub fn update_nft(&mut self, args: UpdateNftArgs) -> Result<()> {
        require_keys_eq!(
            *self.metadata.owner,
            self.metadata_program.key(),
            NftError::InvalidMetadataAccount
        );

        let metadata = Metadata::try_from(&self.metadata.to_account_info())
            .map_err(|_| error!(NftError::MetadataDeserializationFailed))?;

        require!(metadata.is_mutable, NftError::MetadataIsImmutable);

        require_keys_eq!(
            metadata.update_authority,
            self.creator.key(),
            NftError::InvalidUpdateAuthority
        );

        let creator_seeds: &[&[u8]] = &[CREATOR_SEED, &[args.creator_bump]];

        let mut data = DataV2 {
            name: metadata.name.clone(),
            symbol: metadata.symbol.clone(),
            uri: metadata.uri.clone(),
            seller_fee_basis_points: metadata.seller_fee_basis_points,
            creators: metadata.creators.clone(),
            collection: metadata.collection.clone(),
            uses: metadata.uses.clone(),
        };
        args.prepare_data(&mut data)?;

        let update_metadata_accounts = UpdateMetadataAccountV2CpiAccounts {
            metadata: &self.metadata.to_account_info(),
            update_authority: &self.creator.to_account_info(),
        };

        let update_metadata_args = UpdateMetadataAccountV2InstructionArgs {
            data: Some(data),
            new_update_authority: None,
            primary_sale_happened: None,
            is_mutable: Some(true),
        };

        let metadata_program = self.metadata_program.to_account_info();
        let update_metadata_cpi = UpdateMetadataAccountV2Cpi::new(
            &metadata_program,
            update_metadata_accounts,
            update_metadata_args,
        );
        update_metadata_cpi.invoke_signed(&[creator_seeds])?;

        Ok(())
    }
}

pub struct UpdateNftArgs {
    pub creator_bump: u8,
    pub name: Option<String>,
    pub symbol: Option<String>,
    pub uri: Option<String>,
    pub seller_fee_basis_points: Option<u16>,
}

impl UpdateNftArgs {
    pub fn prepare_data(self, data: &mut DataV2) -> Result<()> {
        if let Some(name) = self.name {
            require!(name.len() <= MAX_NAME_LENGTH, NftError::NameTooLong);
            data.name = name;
        }
        if let Some(symbol) = self.symbol {
            require!(symbol.len() <= MAX_SYMBOL_LENGTH, NftError::SymbolTooLong);
            data.symbol = symbol;
        }
        if let Some(uri) = self.uri {
            require!(uri.len() <= MAX_URI_LENGTH, NftError::UriTooLong);
            data.uri = uri;
        }
        if let Some(fee) = self.seller_fee_basis_points {
            require!(fee <= 10_000, NftError::InvalidSellerFee);
            data.seller_fee_basis_points = fee;
        }
        Ok(())
    }
}
