mod constants;
mod error;
mod instructions;
mod metadata_program;

use anchor_lang::prelude::*;

use crate::instructions::*;

declare_id!("DdUiStqZaLRHNqYF2b9Rgi5JDr1T6u7kgg2rJRfM7w1W");

#[program]
pub mod anchor_mpl_nft {
    use super::*;

    pub fn init_nft(
        ctx: Context<InitNft>,
        name: String,
        symbol: String,
        uri: String,
        seller_fee_basis_points: u16,
    ) -> Result<()> {
        let args = InitNftArgs {
            creator_bump: ctx.bumps.creator,
            mint_authority_bump: ctx.bumps.mint_authority,
            uri,
            name,
            symbol,
            seller_fee_basis_points,
        };
        ctx.accounts.init_nft(args)?;
        msg!("NFT successfully created!");
        Ok(())
    }

    pub fn mint_nft(ctx: Context<MintNft>) -> Result<()> {
        ctx.accounts.mint_nft(ctx.bumps.mint_authority)?;
        msg!("NFT successfully minted!");
        Ok(())
    }

    pub fn init_master_edition(
        ctx: Context<InitMasterEdition>,
        max_supply: Option<u64>,
    ) -> Result<()> {
        ctx.accounts
            .init_master_edition(ctx.bumps.mint_authority, max_supply)?;
        msg!("Master edition successfully setted");
        Ok(())
    }

    pub fn update_nft(
        ctx: Context<UpdateNft>,
        uri: Option<String>,
        name: Option<String>,
        symbol: Option<String>,
        seller_fee_basis_points: Option<u16>,
    ) -> Result<()> {
        let args = UpdateNftArgs {
            creator_bump: ctx.bumps.creator,
            name,
            symbol,
            uri,
            seller_fee_basis_points,
        };
        ctx.accounts.update_nft(args)?;
        msg!("NFT successfully upgraded!");
        Ok(())
    }
}
