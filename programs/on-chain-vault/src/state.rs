use anchor_lang::prelude::*;

#[account]
pub struct Vault {
    pub vault_authority: Pubkey,
    pub locked: bool,
    pub bump: u8,  // Add this field to store the PDA bump seed
}

impl Vault {
    pub const INIT_SPACE: usize = 32 + 1 + 1; // pubkey + bool + bump
}
