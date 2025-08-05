//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
//-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke_signed;
use anchor_lang::solana_program::system_instruction::transfer;

use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, address = vault.vault_authority)]
    pub vault_authority: Signer<'info>,

    /// CHECK: PDA vault account where funds are stored
    #[account(
        mut,
        seeds = [b"vault", vault.vault_authority.as_ref()],
        bump
    )]
    pub vault_account: AccountInfo<'info>,

    #[account(
        mut,
        has_one = vault_authority,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,

    pub system_program: Program<'info, System>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    if ctx.accounts.vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    let vault_balance = **ctx.accounts.vault_account.lamports.borrow();
    if vault_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    // ✅ Manually transfer lamports (because PDA carries data)
    **ctx.accounts.vault_account.try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.vault_authority.try_borrow_mut_lamports()? += amount;

    emit!(WithdrawEvent {
        vault: ctx.accounts.vault.key(),
        vault_authority: ctx.accounts.vault_authority.key(),
        amount,
    });

    Ok(())
}

