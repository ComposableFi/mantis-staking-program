use anchor_lang::{
    accounts::{account::Account, signer::Signer},
    context::Context,
    prelude::*,
    Accounts, Result, ToAccountInfo,
};
use anchor_spl::token::TokenAccount;

use crate::{error::ErrorCode, state::merkle_distributor::MerkleDistributor};

/// [merkle_distributor::set_clawback_receiver] accounts.
#[derive(Accounts)]
pub struct SetStaking<'info> {
    /// The [MerkleDistributor].
    #[account(mut)]
    pub distributor: Account<'info, MerkleDistributor>,

    /// Admin signer
    #[account(mut, address = distributor.admin @ ErrorCode::Unauthorized)]
    pub admin: Signer<'info>,
}

/// Sets new clawback receiver token account
/// CHECK:
///     1. The new clawback receiver is not the same as the old one
#[allow(clippy::result_large_err)]
pub fn handle_set_staking(ctx: Context<SetStaking>, staking: Option<Pubkey>, duration: i64) -> Result<()> {
    let distributor = &mut ctx.accounts.distributor;

    distributor.staking_contract_address = staking;
    distributor.duration = duration;

    // Note: might get truncated, do not rely on
    msg!(
        "set new staking {:?} and duration {}",
        staking,
        duration
    );

    Ok(())
}
