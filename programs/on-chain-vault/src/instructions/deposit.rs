//-------------------------------------------------------------------------------
///
/// TASK: Implement the deposit functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the user has enough balance to deposit
/// - Verify that the vault is not locked
/// - Transfer lamports from user to vault_account using CPI (Cross-Program Invocation)
/// - Emit a deposit event after successful transfer
/// 
//-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction::transfer;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::DepositEvent;

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    /// CHECK: This PDA receives SOL. Seeds and bump are validated.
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

    /// CHECK: Only used for seed verification via `has_one`
    pub vault_authority: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

pub fn _deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let vault = &ctx.accounts.vault;

    // 🔒 Check if vault is locked
    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    // 💰 Check if user has enough balance
    if **ctx.accounts.user.lamports.borrow() < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    // 🚀 Perform the SOL transfer from user → vault_account PDA
    invoke(
        &transfer(&ctx.accounts.user.key(), &ctx.accounts.vault_account.key(), amount),
        &[
            ctx.accounts.user.to_account_info(),
            ctx.accounts.vault_account.clone(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    // 📢 Emit the DepositEvent
    emit!(DepositEvent {
        user: ctx.accounts.user.key(),
        vault: vault.key(),
        amount,
    });

    Ok(())
}


