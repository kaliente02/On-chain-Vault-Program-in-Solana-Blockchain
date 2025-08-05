use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError {
    #[msg("The vault is locked.")]
    VaultLocked,

    #[msg("Insufficient balance in vault.")]
    InsufficientBalance,

    #[msg("Bump not found for PDA.")]
    MissingBump,
}
