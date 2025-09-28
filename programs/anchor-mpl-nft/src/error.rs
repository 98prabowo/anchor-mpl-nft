use anchor_lang::prelude::*;

#[error_code]
pub enum NftError {
    #[msg("Failed to deserialize metadata account. It might not be initialized or is corrupted.")]
    MetadataDeserializationFailed,

    #[msg("Update authority mismatch.")]
    InvalidUpdateAuthority,

    #[msg("Wrong metadata account owner, must owned by metadata program.")]
    InvalidMetadataAccount,

    #[msg("Attempted to reinitialize existing metadata.")]
    MetadataAlreadyExist,

    #[msg("Attempted to update immutable metadata.")]
    MetadataIsImmutable,

    #[msg("Seller Fee mismatch, must be less than 10000.")]
    InvalidSellerFee,

    #[msg("Name too long, must be less than 32 characters.")]
    NameTooLong,

    #[msg("Symbol too long, must be less than 10 characters.")]
    SymbolTooLong,

    #[msg("Uri too long, must be less than 200 characters.")]
    UriTooLong,
}
