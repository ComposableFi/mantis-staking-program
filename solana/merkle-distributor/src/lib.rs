//! A program for distributing tokens efficiently via uploading a [Merkle root](https://en.wikipedia.org/wiki/Merkle_tree).
//!
//! This program is largely based off of [Uniswap's Merkle Distributor](https://github.com/Uniswap/merkle-distributor).
//!
//! # Rationale
//!
//! Although Solana has low fees for executing transactions, it requires staking tokens to pay for storage costs, also known as "rent". These rent costs can add up when sending tokens to thousands or tens of thousands of wallets, making it economically unreasonable to distribute tokens to everyone.
//!
//! The Merkle distributor, pioneered by [Uniswap](https://github.com/Uniswap/merkle-distributor), solves this issue by deriving a 256-bit "root hash" from a tree of balances. This puts the gas cost on the claimer. Solana has the additional advantage of being able to reclaim rent from closed token accounts, so the net cost to the user should be around `0.000010 SOL` (at the time of writing).
//!
//! The Merkle distributor is also significantly easier to manage from an operations perspective, since one does not need to send a transaction to each individual address that may be redeeming tokens.

#![allow(clippy::too_many_arguments)]
use anchor_lang::prelude::*;
use instructions::*;
use solana_security_txt::security_txt;
use state::{claim_status::ClaimStatus, merkle_distributor::MerkleDistributor};

pub mod error;
pub mod instructions;
pub mod state;

security_txt! {
    // Required fields
    name: "Merkle Distributor",
    project_url: "https://www.mantis.app/",
    contacts: "email:support@composablefoundation.com",
    policy: "https://github.com/ComposableFi/mantis-staking-program/solana/merkle-distributor",
    // Optional Fields
    preferred_languages: "en",
    source_code: "https://github.com/ComposableFi/mantis-staking-program/solana/merkle-distributor"
}

declare_id!("A7rDhNV2tVn5gS7g3yWeZAFpsixKXmRdjqHtLXLnYy41");

#[program]
pub mod merkle_distributor {

    use state::{claim_status::StakedItem, claimed_event::StakedEvent};

    use super::*;

    /// READ THE FOLLOWING:
    ///
    /// This instruction is susceptible to frontrunning that could result in loss of funds if not handled properly.
    ///
    /// An attack could look like:
    /// - A legitimate user opens a new distributor.
    /// - Someone observes the call to this instruction.
    /// - They replace the clawback_receiver, admin, or time parameters with their own.
    ///
    /// One situation that could happen here is the attacker replaces the admin and clawback_receiver with their own
    /// and sets the clawback_start_ts with the minimal time allowed. After clawback_start_ts has elapsed,
    /// the attacker can steal all funds from the distributor to their own clawback_receiver account.
    ///
    /// HOW TO AVOID:
    /// - When you call into this instruction, ensure your transaction succeeds.
    /// - To be extra safe, after your transaction succeeds, read back the state of the created MerkleDistributor account and
    ///   assert the parameters are what you expect, most importantly the clawback_receiver and admin.
    /// - If your transaction fails, double check the value on-chain matches what you expect.
    #[allow(clippy::result_large_err)]
    pub fn new_distributor(
        ctx: Context<NewDistributor>,
        version: u64,
        root: [u8; 32],
        max_total_claim: u64,
        max_num_nodes: u64,
        start_vesting_ts: i64,
        end_vesting_ts: i64,
        clawback_start_ts: i64,
        staking_contract_address: Option<Pubkey>,
    ) -> Result<()> {
        handle_new_distributor(
            ctx,
            version,
            root,
            max_total_claim,
            max_num_nodes,
            start_vesting_ts,
            end_vesting_ts,
            clawback_start_ts,
            staking_contract_address
        )
    }

    #[allow(clippy::result_large_err)]
    pub fn new_claim(
        ctx: Context<NewClaim>,
        amount_unlocked: u64,
        amount_locked: u64,
        proof: Vec<[u8; 32]>,
    ) -> Result<()> {
        handle_new_claim(ctx, amount_unlocked, amount_locked, proof)
    }

    #[allow(clippy::result_large_err)]
    pub fn claim_new_claim(
        ctx: Context<ClaimNewClaim>,
        _page_index: u8,
    ) -> Result<()> {
        handle_claim_new_claim(ctx)
    }

    #[allow(clippy::result_large_err)]
    pub fn admin_new_claim(
        ctx: Context<AdminNewClaim>,
        amount_unlocked: u64,
        amount_locked: u64,
        page_index: u8,
        claimant: Pubkey,
    ) -> Result<()> {
        handle_admin_new_claim(ctx, amount_unlocked, amount_locked, page_index, claimant)
    }


    #[allow(clippy::result_large_err)]
    pub fn remove_new_claim(
        ctx: Context<RemoveNewClaim>,
        amount_unlocked: u64,
        amount_locked: u64,
        proof: Vec<[u8; 32]>,
        claimant: Pubkey,
    ) -> Result<()> {
        handle_remove_new_claim(ctx, amount_unlocked, amount_locked, proof, claimant)
    }

    #[allow(clippy::result_large_err)]
    pub fn claim_locked(ctx: Context<ClaimLocked>) -> Result<()> {
        handle_claim_locked(ctx)
    }

    #[allow(clippy::result_large_err)]
    pub fn remove_claim(ctx: Context<RemoveLocked>, claimant: Pubkey) -> Result<()> {
        handle_remove_claim(ctx, claimant)
    }

    #[allow(clippy::result_large_err)]
    pub fn clawback(ctx: Context<Clawback>) -> Result<()> {
        handle_clawback(ctx)
    }

    #[allow(clippy::result_large_err)]
    pub fn set_clawback_receiver(ctx: Context<SetClawbackReceiver>) -> Result<()> {
        handle_set_clawback_receiver(ctx)
    }

    #[allow(clippy::result_large_err)]
    pub fn set_staking(ctx: Context<SetStaking>, staking: Option<Pubkey>, duration: i64) -> Result<()> {
        handle_set_staking(ctx, staking, duration)
    }

    #[allow(clippy::result_large_err)]
    pub fn set_admin(ctx: Context<SetAdmin>) -> Result<()> {
        handle_set_admin(ctx)
    }

    #[allow(clippy::result_large_err)]
    pub fn update_stake(
        ctx: Context<SetStake>,
        amount: u64,
        is_staked: bool, //true if staked, false if unstaked
    ) -> Result<()> {
        // Check program ID
        let caller_program_id = get_staking_caller(&ctx.accounts.instruction)?;
        let staking_contract = ctx.accounts.distributor.staking_contract_address;
        if staking_contract.is_some(){
            if caller_program_id != staking_contract.unwrap() {
                return Err(crate::error::ErrorCode::IncorrectProgramId.into());
            }
        }
        

        // Get the current timestamp
        let current_ts = Clock::get()?.unix_timestamp;
        let claimer_status = &mut ctx.accounts.claim_status;
        let claimer_state_acc_info = claimer_status.to_account_info();
        let mut current_data_len = claimer_state_acc_info.data_len();

        if is_staked {
            if claimer_status.staked_list.len() >= 10 {
                let required_space = current_data_len + 25;
                allocate_space(
                    claimer_state_acc_info,
                    ctx.accounts.sender.to_account_info(),
                    required_space,
                    current_data_len,
                )?;
                current_data_len = required_space;
            }
            // Handle staking: Add a new item to `staked_list`
            claimer_status.staked_list.push(StakedItem {
                stake_amount: amount,
                stake_timestamp_start: Some(current_ts),
                already_staked_duration_time: 0,
            });
        } else {
            // Handle unstaking: Process the required unstake amount
            let mut remaining_unstake_amount = amount;

            // We need a new list to store updated staked items after partial unstaking
            let mut new_staked_item = None;

            for staked_item in claimer_status.staked_list.iter_mut() {
                if remaining_unstake_amount == 0 {
                    // If no more amount needs to be unstaked, keep the rest as-is
                    break;
                }

                // Only process items that have a start timestamp (still staked)
                let Some(stake_timestamp_start) = staked_item.stake_timestamp_start else {
                    continue;
                };

                // Calculate time staked and update the duration
                let time_staked = current_ts.checked_sub(stake_timestamp_start)
                    .ok_or(crate::error::ErrorCode::ArithmeticError)?;
                staked_item.already_staked_duration_time = staked_item
                    .already_staked_duration_time
                    .checked_add(time_staked)
                    .ok_or(crate::error::ErrorCode::ArithmeticError)?;

                if staked_item.stake_amount <= remaining_unstake_amount {
                    // Fully unstake this item and update the remaining amount
                    remaining_unstake_amount -= staked_item.stake_amount;
                } else {
                    // Partially unstake: Keep original as-is, and create a new item for unstaked portion
                    new_staked_item = Some(StakedItem {
                        stake_amount: staked_item.stake_amount - remaining_unstake_amount,
                        stake_timestamp_start: Some(current_ts), // New start time for remaining amount
                        already_staked_duration_time: 0,
                    });

                    // Adjust the original item to reflect the unstaked portion
                    staked_item.stake_amount = remaining_unstake_amount;
                    staked_item.stake_timestamp_start = None;
                    remaining_unstake_amount = 0;
                }
            }

            if let Some(new_item) = new_staked_item.clone() {
                if claimer_status.staked_list.len() >= 10 {
                    let required_space = current_data_len + 25;
                    allocate_space(
                        claimer_state_acc_info,
                        ctx.accounts.sender.to_account_info(),
                        required_space,
                        current_data_len,
                    )?;
                    current_data_len = required_space;
                }
                claimer_status.staked_list.push(new_item);
            }
        }

        emit!(StakedEvent {
            claimant: ctx.accounts.sender.key(),
            amount: amount,
            is_staked: is_staked,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct SetStake<'info> {
    #[account(mut)]
    sender: Signer<'info>,

    #[account(mut)]
    distributor: Account<'info, MerkleDistributor>,

    /// Claim Status PDA
    #[account(
        mut,
        seeds = [
            b"ClaimStatus".as_ref(),
            sender.key().to_bytes().as_ref(),
            distributor.key().to_bytes().as_ref()
        ],
        bump,
    )]
    claim_status: Account<'info, ClaimStatus>,

    system_program: Program<'info, System>,

    #[account(address = solana_program::sysvar::instructions::ID)]
    /// CHECK: Used for getting the caller program id to verify if the right
    /// program is calling the method.
    instruction: UncheckedAccount<'info>,
}

fn get_staking_caller(ix_sysvar: &AccountInfo) -> Result<Pubkey> {
    let caller_program_id =
        solana_program::sysvar::instructions::get_instruction_relative(
            0, ix_sysvar,
        )?
        .program_id;
    Ok(caller_program_id)
}

pub fn allocate_space<'a>(
    account: AccountInfo<'a>,
    payer: AccountInfo<'a>,
    required_data_len: usize,
    current_data_len: usize,
) -> Result<()> {
    let rent = Rent::get()?;
    if required_data_len > current_data_len {
        let new_rent = rent.minimum_balance(required_data_len);
        let existing_lamports = account.lamports();
        if new_rent > existing_lamports {
            msg!("Allocating space");
            anchor_lang::solana_program::program::invoke(
                &anchor_lang::solana_program::system_instruction::transfer(
                    &payer.key,
                    &account.key,
                    new_rent - existing_lamports,
                ),
                &[payer.clone(), account.clone()],
            )?;
        }
        account.realloc(required_data_len, false)?;
    }
    Ok(())
}
