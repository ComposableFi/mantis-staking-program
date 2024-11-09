use anchor_lang::{
    accounts::{account::Account, program::Program, signer::Signer},
    context::{Context, CpiContext},
    emit,
    prelude::*,
    Accounts, Result, ToAccountInfo,
};
use anchor_spl::token::{self, Token, TokenAccount};

use crate::{
    error::ErrorCode,
    state::{
        claim_status::ClaimStatus,
        claimed_event::{ClaimedEvent, StakedEvent},
        merkle_distributor::MerkleDistributor,
    },
};

/// [merkle_distributor::claim_locked] accounts.
#[derive(Accounts)]
pub struct UnstakeStopVesting<'info> {
    /// The [MerkleDistributor].
    #[account(mut)]
    pub distributor: Account<'info, MerkleDistributor>,

    /// Claim Status PDA
    #[account(
        mut,
        seeds = [
            b"ClaimStatus".as_ref(),
            claimant.key().to_bytes().as_ref(),
            distributor.key().to_bytes().as_ref()
        ],
        bump,
    )]
    pub claim_status: Account<'info, ClaimStatus>,

    // /// Distributor ATA containing the tokens to distribute.
    // #[account(
    //     mut,
    //     associated_token::mint = distributor.mint,
    //     associated_token::authority = distributor.key(),
    //     address = distributor.token_vault,
    // )]
    // pub from: Account<'info, TokenAccount>,

    // /// Account to send the claimed tokens to.
    // /// Claimant must sign the transaction and can only claim on behalf of themself
    // #[account(mut, token::authority = claimant.key())]
    // pub to: Account<'info, TokenAccount>,
    /// Who is claiming the tokens.
    // #[account(mut, address = to.owner @ ErrorCode::OwnerMismatch)] //TODO ? address?
    #[account(mut)]
    pub claimant: Signer<'info>,

    /// SPL [Token] program.
    pub token_program: Program<'info, Token>,
}

/// Claim locked tokens as they become unlocked.
/// Check:
///     1. The claim window has not expired and the distributor has not been clawed back
///     2. The withdraw-able amount is greater than 0
///     3. The locked amount withdrawn is ≤ than the locked amount
///     4. The distributor amount claimed is ≤ than the max total claim
#[allow(clippy::result_large_err)]
pub fn handle_unstake_stop_vesting(
    ctx: Context<UnstakeStopVesting>, amount: u64,
) -> Result<()> {
    if amount == 0 {
        return Ok(());
    }
    let distributor = &ctx.accounts.distributor;

    let claim_status = &mut ctx.accounts.claim_status;
    let curr_ts = Clock::get()?.unix_timestamp;

    require!(curr_ts < distributor.start_ts, ErrorCode::TimeWindowStakeToVestNotStartedYet);

    require!(!distributor.clawed_back, ErrorCode::ClaimExpired);

    let mut unstake_amount = 0;

    for i in claim_status.staked_list.iter_mut(){
        let Some(stake_timestamp_start) = i.stake_timestamp_start else{
            continue;
        };
        i.stake_timestamp_start = None;
        let diff = curr_ts.checked_sub(stake_timestamp_start).ok_or(ErrorCode::ArithmeticError)?;
        i.already_staked_duration_time = i.already_staked_duration_time.checked_add(diff).ok_or(ErrorCode::ArithmeticError)?;
        unstake_amount += i.stake_amount;
    }



    // let Some(stake_timestamp_start) = claim_status.stake_timestamp_start else {
    //     require!(false, ErrorCode::NothingStaked);
    //     return Ok(());
    // };
    // todo!("Unstake the amount from the staking contract"); //or stake here to escrow account?

    // let current_stake_duration = curr_ts
    //     .checked_sub(stake_timestamp_start)
    //     .ok_or(ErrorCode::ArithmeticError)?;
    // claim_status.stake_timestamp_start = None;
    // claim_status.already_staked_duration_time = claim_status
    //     .already_staked_duration_time
    //     .checked_add(current_stake_duration)
    //     .ok_or(ErrorCode::ArithmeticError)?;

    // let amount =
    //     claim_status.amount_withdrawable(curr_ts, distributor.start_ts, distributor.end_ts, distributor.duration)?;

    // require!(amount > 0, ErrorCode::InsufficientUnlockedTokens);

    //TODO stake the amount to the distributor or CPIs to other program to stake the desired amount from this instruction

    // let seeds = [
    //     b"MerkleDistributor".as_ref(),
    //     &distributor.mint.to_bytes(),
    //     &distributor.version.to_le_bytes(),
    //     &[ctx.accounts.distributor.bump],
    // ];

    // token::transfer(
    //     CpiContext::new(
    //         ctx.accounts.token_program.to_account_info(),
    //         token::Transfer {
    //             from: ctx.accounts.from.to_account_info(),
    //             to: ctx.accounts.to.to_account_info(),
    //             authority: ctx.accounts.distributor.to_account_info(),
    //         },
    //     )
    //     .with_signer(&[&seeds[..]]),
    //     amount,
    // )?;

    // claim_status.locked_amount_withdrawn = claim_status
    //     .locked_amount_withdrawn
    //     .checked_add(amount)
    //     .ok_or(ErrorCode::ArithmeticError)?;

    // require!(
    //     claim_status.locked_amount_withdrawn <= claim_status.locked_amount,
    //     ErrorCode::ExceededMaxClaim
    // );

    // let distributor = &mut ctx.accounts.distributor;
    // distributor.total_amount_claimed = distributor
    //     .total_amount_claimed
    //     .checked_add(amount)
    //     .ok_or(ErrorCode::ArithmeticError)?;

    // require!(
    //     distributor.total_amount_claimed <= distributor.max_total_claim,
    //     ErrorCode::ExceededMaxClaim
    // );

    // let remaining_seconds = match curr_ts < distributor.end_ts {
    //     true => distributor.end_ts - curr_ts,
    //     false => 0,
    // };

    // let days = remaining_seconds / (24 * 60 * 60); // number of days
    // let seconds_after_days = remaining_seconds % (24 * 60 * 60); // Remaining seconds after subtracting full days

    // // Note: might get truncated, do not rely on
    // msg!(
    //     "Withdrew amount {} with {} days and {} seconds left in lockup",
    //     amount,
    //     days,
    //     seconds_after_days,
    // );
    emit!(StakedEvent {
        claimant: ctx.accounts.claimant.key(),
        amount: unstake_amount,
    });
    Ok(())
}
