use anchor_lang::{
    accounts::{account::Account, program::Program, signer::Signer},
    context::{Context, CpiContext},
    emit,
    prelude::*,
    Accounts, Result, ToAccountInfo,
};
use anchor_spl::token::{self, Mint, Token, TokenAccount};

use crate::{
    error::ErrorCode,
    state::{
        claim_status::{ClaimStatus, StakedItem},
        claimed_event::{ClaimedEvent, StakedEvent},
        merkle_distributor::MerkleDistributor,
    },
};

pub const ESCROW_SEED: &[u8] = b"escrow";

/// [merkle_distributor::claim_locked] accounts.
#[derive(Accounts)]
pub struct StakeToVest<'info> {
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

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = claimant, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    #[account(init_if_needed, payer = claimant, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = distributor)]
    pub escrow_token_account: Account<'info, TokenAccount>,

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

    pub system_program: Program<'info, System>,
}

/// Claim locked tokens as they become unlocked.
/// Check:
///     1. The claim window has not expired and the distributor has not been clawed back
///     2. The withdraw-able amount is greater than 0
///     3. The locked amount withdrawn is ≤ than the locked amount
///     4. The distributor amount claimed is ≤ than the max total claim
#[allow(clippy::result_large_err)]
pub fn handle_stake_to_vest(ctx: Context<StakeToVest>, amount: u64) -> Result<()> {
    let distributor = &ctx.accounts.distributor;

    let claim_status = &mut ctx.accounts.claim_status;
    let curr_ts = Clock::get()?.unix_timestamp;

    require!(!distributor.clawed_back, ErrorCode::ClaimExpired);

    require!(curr_ts >= distributor.end_ts, ErrorCode::TimeWindowStakeToVestFinished);

    require!(curr_ts < distributor.start_ts, ErrorCode::TimeWindowStakeToVestNotStartedYet);

    let mut left_to_stake = amount;
    for i in claim_status.staked_list.iter_mut() {
        if i.stake_timestamp_start.is_none() && i.already_staked_duration_time < distributor.duration && left_to_stake >= i.stake_amount{
            i.stake_timestamp_start = Some(curr_ts);
            left_to_stake -= i.stake_amount;
        }
    }
    if left_to_stake > 0 {
        if claim_status.staked_list.len() >= 20 {
            return Err(ErrorCode::ExceededMaxStakeList.into());
        }
        claim_status.staked_list.push(StakedItem {
            stake_amount: left_to_stake,
            stake_timestamp_start: Some(curr_ts),
            already_staked_duration_time: 0,
        });
    }

    // require!(distributor.mint != ctx.accounts.token_mint.key(), ErrorCode::IncorrentMintAccount);

    // require!(claim_status.stake_timestamp_start.is_none(), ErrorCode::AlreadyStakedAndVestingInProgress);
    // claim_status.stake_timestamp_start = Some(curr_ts);

    // let stake_amount = claim_status.unlocked_amount;
    // require!(ctx.accounts.staker_token_account.amount < stake_amount, ErrorCode::NotEnogthTokenToStakeToStartVesting);
    // //TODO stake to staking contract
    // todo!("Stake the amount to the staking contract"); //or stake here to escrow account?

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
        amount: amount,
    });
    Ok(())
}
