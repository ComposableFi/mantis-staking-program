use std::collections::{HashMap};

use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};
use anchor_spl::token_2022::spl_token_2022::solana_zk_token_sdk::encryption::pedersen::H;
use pyth_solana_receiver_sdk::price_update::PriceUpdateV2;
use solana_ibc::program::SolanaIbc;

declare_id!("H69iS4rPnrRAMciLJcpEY3tRtFro7Mo7a2YAU8Q1busv");

pub const COMMON_SEED: &[u8] = b"common";
pub const EPOCH_SEED: &[u8] = b"epoch";
pub const ESCROW_SEED: &[u8] = b"escrow";
pub const REWARD_SEED: &[u8] = b"reward";
pub const RECEIPT_SEED: &[u8] = b"receipt";

pub const LST_STAKE_SEED: &[u8] = b"lststake";


pub const RECEIPT_TOKEN_DECIMALS: u8 = 9;
pub const SOL_DECIMALS: u8 = 9;
pub const EPOCH_INDEX_CAPACITY: u8 = 200;

pub const SOL_PRICE_FEED_ID: &str =
    "0xef0d8b6fda2ceba41da15d4095d1da392a0d2f8ed0c6c7bc0f4cfac8c280b56d";

#[cfg(test)]
mod tests;

#[program]
pub mod restaking_v2 {
    use std::collections::BTreeSet;

    use anchor_spl::token::{Burn, MintTo, Transfer};
    use pyth_solana_receiver_sdk::price_update::get_feed_id_from_hex;

    use super::*;

    pub fn initialize_staking(
        ctx: Context<InitializeStakingMode2>,
        // whitelisted_token: Pubkey,
        paused: bool,
        // unstaking_period: u64,
    ) -> Result<()> {
        msg!("Initializng Restaking program");

        let common_state = &mut ctx.accounts.common_state;

        // common_state.admin = ctx.accounts.admin.key();
        // common_state.bump = *ctx.bumps.get("common_state").unwrap(); ??
        // common_state.whitelisted_token = whitelisted_token;
        // common_state.mint = ctx.accounts.mint.key();
        common_state.paused_mode_2 = paused;
        // common_state.unstaking_period = unstaking_period;

        Ok(())
    }

    pub fn initialize_staking_mode_1(
        ctx: Context<InitializeStakingMode1>,
        whitelisted_token: Pubkey,
        paused: bool,
        unstaking_period: u64,
    ) -> Result<()> {
        msg!("Initializng Restaking program");

        let common_state = &mut ctx.accounts.common_state;

        common_state.admin = ctx.accounts.admin.key();
        // common_state.bump = *ctx.bumps.get("common_state").unwrap(); ??
        common_state.whitelisted_token = whitelisted_token;
        common_state.mint = ctx.accounts.mint.key();
        common_state.paused_mode_1 = paused;
        common_state.paused_mode_2 = true;
        common_state.exchange_rate_lsmantis_to_mantis = 1f64;
        common_state.unstaking_period = unstaking_period;

        Ok(())
    }

    /// Deposit tokens in the escrow and mint receipt tokens to the staker while updating the
    /// stake for the validators on the guest chain.
    ///
    /// Fails if
    /// - token to be staked is not whitelisted
    /// - staker does not have enough tokens
    /// - accounts needed to call guest chain program are missing
    pub fn deposit_staking_mode_2(ctx: Context<DepositStakingMode2>, amount: u64) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let lst_stake_status = &mut ctx.accounts.stake_status;

        lst_stake_status.staker = *ctx.accounts.staker.to_account_info().key;
        lst_stake_status.unstake_list = vec![];

        let stake_token_mint = &ctx.accounts.token_mint.key();

        if common_state.whitelisted_token != *stake_token_mint {
            return Err(error!(ErrorCodes::InvalidTokenMint));
        }

        if common_state.paused_mode_2 {
            return Err(error!(ErrorCodes::TokenDepositIsPaused));
        }

        if ctx.accounts.staker_token_account.amount < amount {
            return Err(error!(ErrorCodes::NotEnoughTokensToStake));
        }

        let bump = ctx.bumps.common_state;
        let seeds = [COMMON_SEED, core::slice::from_ref(&bump)];
        let seeds = seeds.as_ref();
        let seeds = core::slice::from_ref(&seeds);

        let transfer_ix = Transfer {
            from: ctx.accounts.staker_token_account.to_account_info(),
            to: ctx.accounts.escrow_token_account.to_account_info(),
            authority: ctx.accounts.staker.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_ix);

        anchor_spl::token::transfer(cpi_ctx, amount)?;

        let mint_to_ix = MintTo {
            mint: ctx.accounts.receipt_token_mint.to_account_info(),
            to: ctx.accounts.staker_receipt_token_account.to_account_info(),
            authority: common_state.to_account_info(),
        };

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            mint_to_ix,
            seeds,
        );

        
        let ls_mantis_amount = (amount as f64 / common_state.exchange_rate_lsmantis_to_mantis) as u64;


        anchor_spl::token::mint_to(cpi_ctx, ls_mantis_amount)?;

        let current_epoch_id = to_epoch_index(Clock::get()?.unix_timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
        let extra_stake_in_next_era = common_state.add_amount_to_next_era_mode_2.entry(current_epoch_id.checked_add(1).ok_or(ErrorCodes::MathError)?).or_insert(0);
        *extra_stake_in_next_era = extra_stake_in_next_era.checked_add(amount).ok_or(ErrorCodes::MathError)?;

        Ok(())
    }

    /// Deposit tokens in the escrow and mint receipt tokens to the staker while updating the
    /// stake for the validators on the guest chain.
    ///
    /// Fails if
    /// - token to be staked is not whitelisted
    /// - staker does not have enough tokens
    /// - accounts needed to call guest chain program are missing
    pub fn deposit_and_stake_mode_1(ctx: Context<DepositStakingMode1>, amount: u64) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let stake_state = &mut ctx.accounts.stake_status;

        let stake_token_mint = &ctx.accounts.token_mint.key();

        if common_state.whitelisted_token != *stake_token_mint {
            return Err(error!(ErrorCodes::InvalidTokenMint));
        }

        if stake_state.stake_list.len() > 9 {
            return Err(error!(ErrorCodes::StakeListFull));
        }

        if common_state.paused_mode_1 {
            return Err(error!(ErrorCodes::TokenDepositIsPaused));
        }

        if ctx.accounts.staker_token_account.amount < amount {
            return Err(error!(ErrorCodes::NotEnoughTokensToStake));
        }

        let bump = ctx.bumps.common_state;
        let seeds = [COMMON_SEED, core::slice::from_ref(&bump)];
        let seeds = seeds.as_ref();
        let seeds = core::slice::from_ref(&seeds);

        let transfer_ix = Transfer {
            from: ctx.accounts.staker_token_account.to_account_info(),
            to: ctx.accounts.escrow_token_account.to_account_info(),
            authority: ctx.accounts.staker.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_ix);

        anchor_spl::token::transfer(cpi_ctx, amount)?;

        let current_epoch_id = to_epoch_index(Clock::get()?.unix_timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
        let extra_stake_in_next_era = common_state.add_amount_to_next_era_mode_1.entry(current_epoch_id.checked_add(1).ok_or(ErrorCodes::MathError)?).or_insert(0);
        *extra_stake_in_next_era = extra_stake_in_next_era.checked_add(amount).ok_or(ErrorCodes::MathError)?;

        stake_state.staker = *ctx.accounts.staker.to_account_info().key;
        let staker_state = StakerState {
            timestamp: Clock::get()?.unix_timestamp,
            amount: amount,
        };
        stake_state.stake_list.push(staker_state);

        Ok(())
    }

    /// Withdraw tokens from the escrow and burn receipt tokens while updating the
    /// stake for the validators on the guest chain.
    ///
    /// Fails if
    /// - staker does not have enough receipt tokens to burn
    /// - accounts needed to call guest chain program are missing
    pub fn unbond_staking_mode_2(ctx: Context<WithdrawStaking>, amount: u64) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let lst_stake_status = &mut ctx.accounts.stake_status;

        let stake_token_mint = &ctx.accounts.token_mint.key();

        if common_state.whitelisted_token != *stake_token_mint {
            return Err(error!(ErrorCodes::InvalidTokenMint));
        }

        let bump = ctx.bumps.common_state;
        let seeds = [COMMON_SEED, core::slice::from_ref(&bump)];
        let seeds = seeds.as_ref();
        let seeds = core::slice::from_ref(&seeds);

        // Check if balance is enough
        let staker_receipt_token_account = &ctx.accounts.staker_receipt_token_account;

        if staker_receipt_token_account.amount < amount {
            return Err(error!(ErrorCodes::NotEnoughReceiptTokensToWithdraw));
        }

        // let transfer_ix = Transfer {
        //     from: ctx.accounts.escrow_token_account.to_account_info(),
        //     to: ctx.accounts.staker_token_account.to_account_info(),
        //     authority: common_state.to_account_info(),
        // };

        // let cpi_ctx = CpiContext::new_with_signer(
        //     ctx.accounts.token_program.to_account_info(),
        //     transfer_ix,
        //     seeds,
        // );

        // anchor_spl::token::transfer(cpi_ctx, amount)?;

        let timestamp_now = Clock::get()?.unix_timestamp;
        let mantis_ls_amount = (amount as f64 * common_state.exchange_rate_lsmantis_to_mantis) as u64;
        lst_stake_status.unstake_list.push(StakerState {
            amount: mantis_ls_amount,
            timestamp: timestamp_now,
        });

        let burn_ix = Burn {
            mint: ctx.accounts.receipt_token_mint.to_account_info(),
            from: ctx.accounts.staker_receipt_token_account.to_account_info(),
            authority: ctx.accounts.staker.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), burn_ix);

        anchor_spl::token::burn(cpi_ctx, amount)?;

        Ok(())
    }

    /// Withdraw tokens from the escrow and burn receipt tokens while updating the
    /// stake for the validators on the guest chain.
    ///
    /// Fails if
    /// - staker does not have enough receipt tokens to burn
    /// - accounts needed to call guest chain program are missing
    pub fn withdraw_staking_mode_2(ctx: Context<WithdrawUnbondedStaking>) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let lst_stake_status = &mut ctx.accounts.stake_status;
        let timestamp_now = Clock::get()?.unix_timestamp;

        let stake_token_mint = &ctx.accounts.token_mint.key();

        if common_state.whitelisted_token != *stake_token_mint {
            return Err(error!(ErrorCodes::InvalidTokenMint));
        }

        let bump = ctx.bumps.common_state;
        let seeds = [COMMON_SEED, core::slice::from_ref(&bump)];
        let seeds = seeds.as_ref();
        let seeds = core::slice::from_ref(&seeds);

        // Check if balance is enough
        let staker_receipt_token_account = &ctx.accounts.staker_receipt_token_account;

        let mut amount_to_withdraw:u64 = 0;
        for i in lst_stake_status.unstake_list.iter_mut() {
            if timestamp_now - i.timestamp > common_state.unstaking_period as i64 {
                amount_to_withdraw = amount_to_withdraw.checked_add(i.amount).ok_or(ErrorCodes::MathError)?;
                i.amount = 0;
            }
        }

        if amount_to_withdraw == 0 {
            return Err(error!(ErrorCodes::NotEnoughReceiptTokensToWithdraw));
        }

        lst_stake_status.unstake_list.retain(|x| x.amount > 0);


        let transfer_ix = Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.staker_token_account.to_account_info(),
            authority: common_state.to_account_info(),
        };

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_ix,
            seeds,
        );

        anchor_spl::token::transfer(cpi_ctx, amount_to_withdraw)?;

        Ok(())
    }

    //unbond wait for unstaking period and then withdraw todo rename fn
    pub fn unbond_staking_mode_1(ctx: Context<WithdrawStakingMode1>, amount: u64) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let staker_state = &mut ctx.accounts.stake_status;

        let stake_token_mint = &ctx.accounts.token_mint.key();

        if common_state.whitelisted_token != *stake_token_mint {
            return Err(error!(ErrorCodes::InvalidTokenMint));
        }

        let bump = ctx.bumps.common_state;
        let seeds = [COMMON_SEED, core::slice::from_ref(&bump)];
        let seeds = seeds.as_ref();
        let seeds = core::slice::from_ref(&seeds);


        let total_stake = staker_state
            .stake_list
            .iter()
            .fold(0, |acc, x| acc + x.amount);
        if total_stake < amount {
            return Err(error!(ErrorCodes::NotEnoughStakeToWithdraw));
        }

        //todo execute auto claim or not allow to withdraw if user not call claim in this epoch
        //this needed to not lose rewards
        let current_epoch_id = to_epoch_index(Clock::get()?.unix_timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
        if staker_state.claim_timestamp.is_none() || to_epoch_index(staker_state.claim_timestamp.unwrap_or_default(), common_state.epoch_0_start_timestamp, common_state.epoch_duration) != current_epoch_id {
            return Err(error!(ErrorCodes::ClaimRewardsBeforeUnstake));
        }

        let mut total_unstake = amount;
        for i in staker_state.stake_list.iter_mut() {
            if total_unstake == 0 {
                break;
            }
            if i.amount <= total_unstake {
                total_unstake -= i.amount;
                i.amount = 0;
            } else {
                i.amount -= total_unstake;
                total_unstake = 0;
            }
        }
        staker_state.stake_list.retain(|x| x.amount > 0);

        staker_state.unstake_list.push(StakerState {
            amount: amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        let current_epoch_id = to_epoch_index(Clock::get()?.unix_timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
        let remove_from_stake_in_next_era = common_state.sub_amount_from_next_era_mode_1.entry(current_epoch_id.checked_add(1).ok_or(ErrorCodes::MathError)?).or_insert(0);
        *remove_from_stake_in_next_era = remove_from_stake_in_next_era.checked_add(amount).ok_or(ErrorCodes::MathError)?;

        Ok(())
    }

    pub fn rebond_staking_mode_1(ctx: Context<RebondStakingMode1>, amount: u64) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let staker_state = &mut ctx.accounts.stake_status;

        let total_unstake = staker_state
            .unstake_list
            .iter()
            .fold(0, |acc, x| acc + x.amount);

        if total_unstake < amount {
            return Err(error!(ErrorCodes::NotEnoughUnstakeToRebond));
        }

        //order by timestamp desc
        staker_state.unstake_list.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        let mut rebonded_amount = 0;
        for i in staker_state.unstake_list.iter_mut(){
            if rebonded_amount == amount {
                break;
            }
            let unstake_epoch_index = to_epoch_index(i.timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
            let unstake_change = common_state.sub_amount_from_next_era_mode_1.entry(unstake_epoch_index.checked_add(1).ok_or(ErrorCodes::MathError)?).or_insert(0);
            if i.amount <= amount {
                rebonded_amount = rebonded_amount.checked_add(i.amount).ok_or(ErrorCodes::MathError)?;
                if *unstake_change >= i.amount {
                    *unstake_change = unstake_change.checked_sub(i.amount).ok_or(ErrorCodes::MathError)?;
                }
                i.amount = 0;
            } else {
                rebonded_amount = rebonded_amount.checked_add(amount).ok_or(ErrorCodes::MathError)?;
                if *unstake_change >= amount {
                    *unstake_change = unstake_change.checked_sub(amount).ok_or(ErrorCodes::MathError)?;
                }
                i.amount = i.amount.checked_sub(amount).ok_or(ErrorCodes::MathError)?;
            }
        }
        //only elements where amount > 0
        staker_state.unstake_list.retain(|x| x.amount > 0);
        staker_state.stake_list.push(StakerState {
            amount: rebonded_amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        let current_epoch_id = to_epoch_index(Clock::get()?.unix_timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
        let extra_stake_in_next_era = common_state.add_amount_to_next_era_mode_1.entry(current_epoch_id.checked_add(1).ok_or(ErrorCodes::MathError)?).or_insert(0);
        *extra_stake_in_next_era = extra_stake_in_next_era.checked_add(amount).ok_or(ErrorCodes::MathError)?;


        Ok(())
    }

    pub fn withdraw_unbonded_stake_mode_1(ctx: Context<WithdrawUnbondStakingMode1>) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let staker_state = &mut ctx.accounts.stake_status;

        let stake_token_mint = &ctx.accounts.token_mint.key();

        if common_state.whitelisted_token != *stake_token_mint {
            return Err(error!(ErrorCodes::InvalidTokenMint));
        }

        let bump = ctx.bumps.common_state;
        let seeds = [COMMON_SEED, core::slice::from_ref(&bump)];
        let seeds = seeds.as_ref();
        let seeds = core::slice::from_ref(&seeds);


        let unstaing_period = common_state.unstaking_period;
        let timestamp_now = Clock::get()?.unix_timestamp as u64;

        let mut total_amount_to_withdraw: u64 = 0;
        let mut new_unstake_list = vec![];
        for i in staker_state.unstake_list.iter() {
            if timestamp_now.checked_sub(i.timestamp as u64).ok_or(ErrorCodes::MathError)? > unstaing_period {
                total_amount_to_withdraw = total_amount_to_withdraw.checked_add(i.amount).ok_or(ErrorCodes::MathError)?;
            } else {
                new_unstake_list.push(i.clone());
            }
        }
        staker_state.unstake_list = new_unstake_list;


        if total_amount_to_withdraw == 0 {
            return Err(error!(ErrorCodes::NotEnoughReceiptTokensToWithdraw));
        }

        let transfer_ix = Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.staker_token_account.to_account_info(),
            authority: common_state.to_account_info(),
        };

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_ix,
            seeds,
        );

        anchor_spl::token::transfer(cpi_ctx, total_amount_to_withdraw)?;

        Ok(())
    }

    pub fn claim_rewards_mode_1(ctx: Context<ClaimRewardMode1>) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let staker_state = &mut ctx.accounts.stake_status;

        let epoch_duration = common_state.epoch_duration;
        let current_epoch_id = to_epoch_index(Clock::get()?.unix_timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
        if current_epoch_id == 0{
            //no reason to call claim when current epoch is the first era ever. no one compound rewards yet.
            return Err(error!(ErrorCodes::ClaimNotAllowedForZeroEpochIndex));
        }

        let stake_token_mint = &ctx.accounts.token_mint.key();

        if common_state.whitelisted_token != *stake_token_mint {
            return Err(error!(ErrorCodes::InvalidTokenMint));
        }

        let bump = ctx.bumps.common_state;
        let seeds = [COMMON_SEED, core::slice::from_ref(&bump)];
        let seeds = seeds.as_ref();
        let seeds = core::slice::from_ref(&seeds);


        let last_claim_epoch_id = match staker_state.claim_timestamp{
            Some(last_claim_timestamp) => {
                let last_claim_epoch_id = to_epoch_index(last_claim_timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
                Some(last_claim_epoch_id)
            },
            None => {
                None
            }
        };

        let mut epoch_list = vec![];
        let mut prev = 0;
        for (index, acc) in ctx.remaining_accounts.iter().enumerate(){
            let epochs_data =
            acc.data.try_borrow().unwrap();
            let mut epochs_accounts: &[u8] = &epochs_data;
            let mut epochs_account =
                EpochsAccount::try_deserialize(&mut epochs_accounts).unwrap();
            if prev == 0 {
                prev = epochs_account.epoch_range_index;
            }
            else{
                if prev.checked_add(1).ok_or(ErrorCodes::MathError)? != epochs_account.epoch_range_index {
                    return Err(error!(ErrorCodes::InvalidEpochIndex));
                }
                prev = epochs_account.epoch_range_index;
            }
            let program_id = ctx.program_id;
            let _ = validate_remaining_accounts(&ctx.remaining_accounts, &program_id, epochs_account.epoch_range_index, index)?;
            epoch_list.append(&mut epochs_account.last_200_epochs);
        }

        //find is the any epoch that equal to current epoch id and last claim epoch id
        let prev_epoch_in_list = epoch_list.iter().find(|x| x.epoch_number == current_epoch_id-1);
        if prev_epoch_in_list.is_none() {
            return Err(error!(ErrorCodes::EpochAccountDoesNotSubmitted));
        }
        let last_claim_epoch_in_list = epoch_list.iter().find(|x| x.epoch_number == last_claim_epoch_id.unwrap_or(0));
        if last_claim_epoch_in_list.is_none() {
            return Err(error!(ErrorCodes::EpochAccountDoesNotSubmitted));
        }

        let mut total_reward_claim :u64 = 0;
        for i in staker_state.stake_list.iter() {
            let stake_epoch_id = to_epoch_index(i.timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
            let all_epoch_to_claim = match last_claim_epoch_id {
                Some(last_claim_epoch_id) => {
                    //need to claim only that bigger then last claim epoch id
                    epoch_list
                    .iter()
                    .filter(|x| {
                        x.epoch_number > stake_epoch_id
                            && x.epoch_number > last_claim_epoch_id
                            && x.epoch_number < current_epoch_id
                    })
                    .collect::<Vec<_>>()
                },
                None => {
                    epoch_list
                    .iter()
                    .filter(|x| {
                        x.epoch_number > stake_epoch_id
                            && x.epoch_number < current_epoch_id
                    })
                    .collect::<Vec<_>>()
                }
            };
            let unbond_on_this_epoch = staker_state.unstake_list.iter().filter(|x| to_epoch_index(x.timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration) <= stake_epoch_id).fold(0, |acc, x| acc + x.amount);
            let my_stake_in_this_epoch = i.amount - unbond_on_this_epoch;
            for y in all_epoch_to_claim {
                //todo recalculate rewards. double check. is it acurate calculation
                
                let total_stake_in_this_epoch = y.total_stake_amount;
                if total_stake_in_this_epoch == 0 {
                    //somethign wrong. skip this epoch
                    continue;
                }
                let total_reward_in_this_epoch = y.total_reward_amount;
                let my_reward = ((total_reward_in_this_epoch.checked_mul(my_stake_in_this_epoch).ok_or(ErrorCodes::MathError)?) as f64)
                    / total_stake_in_this_epoch as f64;
                total_reward_claim = total_reward_claim.checked_add(my_reward as u64).ok_or(ErrorCodes::MathError)?;
            }
        }

        staker_state.claim_timestamp = Some(Clock::get()?.unix_timestamp);

        let mut sum_of_stake_older_then_2_epoch_ago:u64 = 0;
        let mut new_stake_list = vec![];
        for i in staker_state.stake_list.iter() {
            let stake_epoch_id = to_epoch_index(i.timestamp, common_state.epoch_0_start_timestamp, common_state.epoch_duration);
            if stake_epoch_id < current_epoch_id.checked_sub(1).ok_or(ErrorCodes::MathError)? {
                sum_of_stake_older_then_2_epoch_ago = sum_of_stake_older_then_2_epoch_ago.checked_add(i.amount).ok_or(ErrorCodes::MathError)?;
            } else {
                new_stake_list.push(i.clone());
            }
        }
        //regroup all stake into one object. this is for optimization so all stake that older then 2 epoch ago will be grouped into one object that means less object to iterate in the future so less calculation needed
        if sum_of_stake_older_then_2_epoch_ago > 0 {
            new_stake_list.push(StakerState {
                amount: sum_of_stake_older_then_2_epoch_ago,
                timestamp: Clock::get()?.unix_timestamp - 2 * epoch_duration as i64,
            });
            staker_state.stake_list = new_stake_list;
        }

        let transfer_ix = Transfer {
            from: ctx.accounts.reward_token_account.to_account_info(),
            to: ctx.accounts.staker_token_account.to_account_info(),
            authority: common_state.to_account_info(),
        };

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_ix,
            seeds,
        );

        anchor_spl::token::transfer(cpi_ctx, total_reward_claim)?;

        Ok(())
    }


    pub fn submit_epoch_rewards_by_admin_both_mode(ctx: Context<SubmitEpochRewards>, epoch_index: u64, epoch_rewards: u64, epoch_range_index: u8) -> Result<()> {
        let epoch_rande_index = epoch_index as u8 % (EPOCH_INDEX_CAPACITY - 1);
        if epoch_rande_index != epoch_range_index {
            return Err(error!(ErrorCodes::InvalidEpochIndex));
        }
        //only able to submit rewards for era that already started
        let current_epoch_index = to_epoch_index(Clock::get()?.unix_timestamp, ctx.accounts.common_state.epoch_0_start_timestamp, ctx.accounts.common_state.epoch_duration);
        if epoch_index != current_epoch_index {
            return Err(error!(ErrorCodes::InvalidEpochIndex));
        }

        let stake_token_mint = &ctx.accounts.token_mint.key();
        if ctx.accounts.common_state.whitelisted_token != *stake_token_mint {
            return Err(error!(ErrorCodes::InvalidTokenMint));
        }

        let total_ls_supply = ctx.accounts.token_mint.supply;


        let common_state = &mut ctx.accounts.common_state;

        let joined_this_era_mode_1 = common_state.add_amount_to_next_era_mode_1.remove(&current_epoch_index).unwrap_or(0);
        let left_this_era_mode_1 = common_state.sub_amount_from_next_era_mode_1.remove(&current_epoch_index).unwrap_or(0);

        let joined_this_era_mode_2 = common_state.add_amount_to_next_era_mode_2.remove(&current_epoch_index).unwrap_or(0);
        let left_this_era_mode_2 = common_state.sub_amount_from_next_era_mode_2.remove(&current_epoch_index).unwrap_or(0);

        
        let new_total_staked_amount_1 = common_state.total_staked_amount_mode_1.checked_add(joined_this_era_mode_1).and_then(|x| x.checked_sub(left_this_era_mode_1)).ok_or(ErrorCodes::MathError)?;
        let new_total_staked_amount_2 = common_state.total_staked_amount_mode_2.checked_add(joined_this_era_mode_2).and_then(|x| x.checked_sub(left_this_era_mode_2)).ok_or(ErrorCodes::MathError)?;

        let epochs_account_state = &mut ctx.accounts.epochs_account_state;
        epochs_account_state.epoch_range_index = epoch_range_index;
        let epoch_exist = epochs_account_state.last_200_epochs.iter().find(|x| x.epoch_number == epoch_index);
        if epoch_exist.is_some() {
            return Err(error!(ErrorCodes::EpochAlreadySubmitted));
        }

        let reward_portion = epoch_rewards.checked_div(new_total_staked_amount_1 + new_total_staked_amount_2).ok_or(ErrorCodes::MathError)?;
        let reward_mode_1 = reward_portion.checked_mul(new_total_staked_amount_1).ok_or(ErrorCodes::MathError)?;
        let reward_mode_2 = reward_portion.checked_mul(new_total_staked_amount_2).ok_or(ErrorCodes::MathError)?;

        epochs_account_state.last_200_epochs.push(EpochState {
            epoch_number: epoch_index,
            total_reward_amount: reward_mode_1,
            total_stake_amount: new_total_staked_amount_1,
            total_stake_mode_2: new_total_staked_amount_1,
            total_reward_amount_mode_2: reward_mode_2,
        });
        common_state.total_staked_amount_mode_1 = new_total_staked_amount_1;
        common_state.total_staked_amount_mode_2 = new_total_staked_amount_2;
        common_state.total_rewards_for_mode_2 = common_state.total_rewards_for_mode_2.checked_add(reward_mode_2).ok_or(ErrorCodes::MathError)?;

        if total_ls_supply == 0 {
            msg!("Total LS supply is 0. Cannot calculate exchange rate. Reset exchange rate to 1");
            common_state.exchange_rate_lsmantis_to_mantis = 1f64;
            return Ok(());
        }
        let new_exchange_rate = (common_state.total_staked_amount_mode_2 + common_state.total_staked_amount_mode_1) as f64 / total_ls_supply as f64;
        if new_exchange_rate > common_state.exchange_rate_lsmantis_to_mantis {
            common_state.exchange_rate_lsmantis_to_mantis = new_exchange_rate;
        }
        else{
            msg!(
                "Exchange rate mantis to lsmantis is not changed. Old: {}, New: {}, epoch: {}",
                common_state.exchange_rate_lsmantis_to_mantis,
                new_exchange_rate,
                epoch_index
            );
        }
        Ok(())
    }

    

    /// Updating admin proposal created by the existing admin. Admin would only be changed
    /// if the new admin accepts it in `accept_admin_change` instruction.
    pub fn change_admin_proposal(
        ctx: Context<UpdateStakingParams>,
        new_admin: Pubkey,
    ) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        msg!(
            "Proposal for changing Admin from {} to {}",
            common_state.admin,
            new_admin
        );

        common_state.new_admin_proposal = Some(new_admin);
        Ok(())
    }

    /// Accepting new admin change signed by the proposed admin. Admin would be changed if the
    /// proposed admin calls the method. Would fail if there is no proposed admin and if the
    /// signer is not the proposed admin.
    pub fn accept_admin_change(ctx: Context<UpdateAdmin>) -> Result<()> {
        let common_state = &mut ctx.accounts.common_state;
        let new_admin = common_state
            .new_admin_proposal
            .ok_or_else(|| error!(ErrorCodes::NoProposedAdmin))?;
        if new_admin != ctx.accounts.new_admin.key() {
            return Err(error!(ErrorCode::ConstraintSigner));
        }

        msg!(
            "Changing Admin from {} to {}",
            common_state.admin,
            common_state.new_admin_proposal.unwrap()
        );
        common_state.admin = new_admin;

        Ok(())
    }

    /// Whitelists new tokens
    ///
    /// This method checks if any of the new token mints which are to be whitelisted
    /// are already whitelisted. If they are the method fails to update the
    /// whitelisted token list.
    pub fn update_token_whitelist_staking(
        ctx: Context<UpdateStakingParamsStaking>,
        new_token_mint: Pubkey,
    ) -> Result<()> {
        let staking_params = &mut ctx.accounts.common_state;

        if staking_params.whitelisted_token == new_token_mint {
            return Err(error!(ErrorCodes::TokenAlreadyWhitelisted));
        }

        staking_params.whitelisted_token = new_token_mint;

        Ok(())
    }

    /// Updates the token pause flag for specified token.
    ///
    /// Requires the admin to call this method.
    pub fn update_token_pause_flag(
        ctx: Context<UpdateStakingParams>,
        mint: Pubkey,
        paused: bool,
    ) -> Result<()> {
        msg!("Updating token pause flag for {} to {}", mint, paused);
        let staking_params = &mut ctx.accounts.common_state;
        let whitelisted_token = staking_params
            .whitelisted_tokens
            .iter_mut()
            .find(|x| x.address == mint)
            .ok_or_else(|| error!(ErrorCodes::InvalidTokenMint))?;

        whitelisted_token.paused = paused;

        Ok(())
    }

    pub fn update_token_pause_flag_staking(
        ctx: Context<UpdateStakingParamsStaking>,
        paused: bool,
    ) -> Result<()> {
        msg!("Updating token pause flag to {}", paused);
        let staking_params = &mut ctx.accounts.common_state;
       
        staking_params.paused_mode_1 = paused;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(init, payer = admin, seeds = [COMMON_SEED], bump, space = 1024)]
    pub common_state: Account<'info, CommonState>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeStaking<'info> {
    #[account(init, payer = admin, seeds = [COMMON_SEED], bump, space = CommonStateStaking::LEN)]
    pub common_state: Account<'info, CommonStateStaking>,

    /// The mint to distribute.
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub admin: Signer<'info>,

    /// The [Associated Token] program.
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeStakingMode1<'info> {
    #[account(init, payer = admin, seeds = [COMMON_SEED], bump, space = CommonStateStaking::LEN)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// The mint to distribute.
    pub mint: Account<'info, Mint>,

    #[account(init_if_needed, payer = admin, seeds = [ESCROW_SEED, &mint.key().to_bytes()], bump, token::mint = mint, token::authority = common_state)]
    pub reward_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub admin: Signer<'info>,

    /// The [Associated Token] program.
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,

    /// The [Token] program.
    pub token_program: Program<'info, Token>,
}


#[derive(Accounts)]
pub struct InitializeStakingMode2<'info> {
    #[account(mut, seeds = [COMMON_SEED], bump, has_one = admin)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    #[account(mut)]
    pub admin: Signer<'info>,

    /// The [Associated Token] program.
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,

    /// The [Token] program.
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    pub staker: Signer<'info>,

    #[account(mut)]
    pub fee_payer: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    #[account(init_if_needed, payer = fee_payer, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    pub escrow_token_account: Account<'info, TokenAccount>,

    #[account(init_if_needed, payer = fee_payer, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    pub receipt_token_mint: Account<'info, Mint>,
    #[account(init_if_needed, payer = fee_payer, associated_token::authority = staker, associated_token::mint = receipt_token_mint)]
    pub staker_receipt_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,

    #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    /// CHECK:
    pub chain: UncheckedAccount<'info>,

    #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    /// CHECK:
    pub trie: UncheckedAccount<'info>,

    pub guest_chain_program: Program<'info, SolanaIbc>,

    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    /// CHECK:
    pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct DepositStakingMode2<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut)]
    pub fee_payer: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// Stake status PDA
    #[account(
        init_if_needed,
        seeds = [
            LST_STAKE_SEED.as_ref(),
            staker.key().to_bytes().as_ref(),
            common_state.key().to_bytes().as_ref()
        ],
        bump,
        space = StakeState::LEN,
        payer = staker
    )]
    pub stake_status: Account<'info, LSTStakeState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    #[account(init_if_needed, payer = fee_payer, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    pub escrow_token_account: Account<'info, TokenAccount>,

    #[account(init_if_needed, payer = fee_payer, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    pub receipt_token_mint: Account<'info, Mint>,
    #[account(init_if_needed, payer = fee_payer, associated_token::authority = staker, associated_token::mint = receipt_token_mint)]
    pub staker_receipt_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,
    // #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub chain: UncheckedAccount<'info>,

    // #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub trie: UncheckedAccount<'info>,

    // pub guest_chain_program: Program<'info, SolanaIbc>,

    // /// The Instructions sysvar.
    // ///
    // /// CHECK: The account is passed on during CPI and destination contract
    // /// performs the validation so this is safe even if we don’t check the
    // /// address.  Nonetheless, the account is checked at each use.
    // #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    // /// CHECK:
    // pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct DepositStakingMode1<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut)]
    pub fee_payer: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// Stake status PDA
    #[account(
        init_if_needed,
        seeds = [
            b"StakeStatus".as_ref(),
            staker.key().to_bytes().as_ref(),
            common_state.key().to_bytes().as_ref()
        ],
        bump,
        space = StakeState::LEN,
        payer = staker
    )]
    pub stake_status: Account<'info, StakeState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    #[account(init_if_needed, payer = fee_payer, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    pub escrow_token_account: Account<'info, TokenAccount>,

    /*
    no need this for mode 1 when there is no lsMantis token back when user stake
    #[account(init_if_needed, payer = fee_payer, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    pub receipt_token_mint: Account<'info, Mint>,
    #[account(init_if_needed, payer = fee_payer, associated_token::authority = staker, associated_token::mint = receipt_token_mint)]
    pub staker_receipt_token_account: Account<'info, TokenAccount>,
    */
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,
    // #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub chain: UncheckedAccount<'info>,

    // #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub trie: UncheckedAccount<'info>,

    // pub guest_chain_program: Program<'info, SolanaIbc>,

    // /// The Instructions sysvar.
    // ///
    // /// CHECK: The account is passed on during CPI and destination contract
    // /// performs the validation so this is safe even if we don’t check the
    // /// address.  Nonetheless, the account is checked at each use.
    // #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    // /// CHECK:
    // pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    pub escrow_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    pub receipt_token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = receipt_token_mint)]
    pub staker_receipt_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,

    #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    /// CHECK:
    pub chain: UncheckedAccount<'info>,

    #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    /// CHECK:
    pub trie: UncheckedAccount<'info>,

    pub guest_chain_program: Program<'info, SolanaIbc>,

    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct WithdrawStaking<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// Stake status PDA
    #[account(
        mut,
        seeds = [
            LST_STAKE_SEED.as_ref(),
            staker.key().to_bytes().as_ref(),
            common_state.key().to_bytes().as_ref()
        ],
        bump,
    )]
    pub stake_status: Account<'info, LSTStakeState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    // #[account(mut, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    // pub escrow_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    pub receipt_token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = receipt_token_mint)]
    pub staker_receipt_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,

    // #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub chain: UncheckedAccount<'info>,

    // #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub trie: UncheckedAccount<'info>,

    // pub guest_chain_program: Program<'info, SolanaIbc>,
    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instruction: UncheckedAccount<'info>,
}


#[derive(Accounts)]
pub struct WithdrawUnbondedStaking<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// Stake status PDA
    #[account(
        mut,
        seeds = [
            LST_STAKE_SEED.as_ref(),
            staker.key().to_bytes().as_ref(),
            common_state.key().to_bytes().as_ref()
        ],
        bump,
    )]
    pub stake_status: Account<'info, LSTStakeState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    pub escrow_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    pub receipt_token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = receipt_token_mint)]
    pub staker_receipt_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,

    // #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub chain: UncheckedAccount<'info>,

    // #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub trie: UncheckedAccount<'info>,

    // pub guest_chain_program: Program<'info, SolanaIbc>,
    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct WithdrawStakingMode1<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// Stake status PDA
    #[account(
        mut,
        seeds = [
            b"StakeStatus".as_ref(),
            staker.key().to_bytes().as_ref(),
            common_state.key().to_bytes().as_ref()
        ],
        bump,
    )]
    pub stake_status: Account<'info, StakeState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    // #[account(mut, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    // pub escrow_token_account: Account<'info, TokenAccount>,

    // #[account(mut, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    // pub receipt_token_mint: Account<'info, Mint>,
    // #[account(mut, token::authority = staker, token::mint = receipt_token_mint)]
    // pub staker_receipt_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,

    // #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub chain: UncheckedAccount<'info>,

    // #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub trie: UncheckedAccount<'info>,

    // pub guest_chain_program: Program<'info, SolanaIbc>,
    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RebondStakingMode1<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// Stake status PDA
    #[account(
        mut,
        seeds = [
            b"StakeStatus".as_ref(),
            staker.key().to_bytes().as_ref(),
            common_state.key().to_bytes().as_ref()
        ],
        bump,
    )]
    pub stake_status: Account<'info, StakeState>,

    // #[account(mut, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    // pub escrow_token_account: Account<'info, TokenAccount>,

    // #[account(mut, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    // pub receipt_token_mint: Account<'info, Mint>,
    // #[account(mut, token::authority = staker, token::mint = receipt_token_mint)]
    // pub staker_receipt_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,

    // #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub chain: UncheckedAccount<'info>,

    // #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub trie: UncheckedAccount<'info>,

    // pub guest_chain_program: Program<'info, SolanaIbc>,
    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct WithdrawUnbondStakingMode1<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// Stake status PDA
    #[account(
        mut,
        seeds = [
            b"StakeStatus".as_ref(),
            staker.key().to_bytes().as_ref(),
            common_state.key().to_bytes().as_ref()
        ],
        bump,
    )]
    pub stake_status: Account<'info, StakeState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [ESCROW_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    pub escrow_token_account: Account<'info, TokenAccount>,

    // #[account(mut, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    // pub receipt_token_mint: Account<'info, Mint>,
    // #[account(mut, token::authority = staker, token::mint = receipt_token_mint)]
    // pub staker_receipt_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,

    // #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub chain: UncheckedAccount<'info>,

    // #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub trie: UncheckedAccount<'info>,

    // pub guest_chain_program: Program<'info, SolanaIbc>,
    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ClaimRewardMode1<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    /// Stake status PDA
    #[account(
        mut,
        seeds = [
            b"StakeStatus".as_ref(),
            staker.key().to_bytes().as_ref(),
            common_state.key().to_bytes().as_ref()
        ],
        bump,
    )]
    pub stake_status: Account<'info, StakeState>,

    pub token_mint: Account<'info, Mint>,
    #[account(mut, token::authority = staker, token::mint = token_mint)]
    pub staker_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [REWARD_SEED, &token_mint.key().to_bytes()], bump, token::mint = token_mint, token::authority = common_state)]
    pub reward_token_account: Account<'info, TokenAccount>,

    // #[account(mut, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state, mint::decimals = RECEIPT_TOKEN_DECIMALS)]
    // pub receipt_token_mint: Account<'info, Mint>,
    // #[account(mut, token::authority = staker, token::mint = receipt_token_mint)]
    // pub staker_receipt_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,

    // #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub chain: UncheckedAccount<'info>,

    // #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    // /// CHECK:
    // pub trie: UncheckedAccount<'info>,

    // pub guest_chain_program: Program<'info, SolanaIbc>,
    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
#[instruction(epoch_range_index: u8)]
pub struct SubmitEpochRewards<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump, has_one = admin)]
    pub common_state: Account<'info, CommonStateStakingMode1>,

    #[account(init_if_needed, payer = admin, seeds = [EPOCH_SEED, &[epoch_range_index]],
        bump, space = 8 + EpochState::LEN)]
    pub epochs_account_state: Account<'info, EpochsAccount>,
    
    pub token_mint: Account<'info, Mint>,

    #[account(mut, seeds = [RECEIPT_SEED, &token_mint.key().to_bytes()], bump, mint::authority = common_state)]
    pub ls_token_mint: Account<'info, Mint>,

    // token_program: Program<'info, Token>,
    system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateTokenPrice<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonState>,

    pub token_mint: Account<'info, Mint>,

    pub token_price_feed: Account<'info, PriceUpdateV2>,
    pub sol_price_feed: Account<'info, PriceUpdateV2>,

    pub system_program: Program<'info, System>,

    #[account(mut, seeds = [solana_ibc::CHAIN_SEED], bump, seeds::program = guest_chain_program)]
    /// CHECK:
    pub chain: UncheckedAccount<'info>,

    #[account(mut, seeds = [solana_ibc::TRIE_SEED], bump, seeds::program = guest_chain_program)]
    /// CHECK:
    pub trie: UncheckedAccount<'info>,

    pub guest_chain_program: Program<'info, SolanaIbc>,

    /// The Instructions sysvar.
    ///
    /// CHECK: The account is passed on during CPI and destination contract
    /// performs the validation so this is safe even if we don’t check the
    /// address.  Nonetheless, the account is checked at each use.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instruction: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct UpdateStakingParams<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump, has_one = admin)]
    pub common_state: Account<'info, CommonState>,
}

#[derive(Accounts)]
pub struct UpdateStakingParamsStaking<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump, has_one = admin)]
    pub common_state: Account<'info, CommonStateStaking>,
}

#[derive(Accounts)]
pub struct UpdateAdmin<'info> {
    #[account(mut)]
    pub new_admin: Signer<'info>,

    #[account(mut, seeds = [COMMON_SEED], bump)]
    pub common_state: Account<'info, CommonState>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Debug, Clone)]
pub struct NewTokenPayload {
    pub address: Pubkey,
    pub oracle_address: Option<String>,
    pub max_update_time_in_sec: u64,
}

/// Struct which stores the token address and price information. The price
/// is updated based on the frequency. It also stores the amount which has been
/// delegated to the validators which is then recalculated with the new price and
/// updated.
///
/// If the price of the token increased by 10%, then the delegations
/// would be increased by 10% and then `update_stake` method would be called.
#[derive(AnchorDeserialize, AnchorSerialize, Debug, Clone)]
pub struct StakeToken {
    pub address: Pubkey, // 32
    pub oracle_address: Option<String>,
    /// Latest price of token wrt to lamports fetched from the oracle.
    ///
    /// The value is always `latest_price * 10^9` so whenever we need the original price,
    /// we need to divide by 10^9
    pub latest_price: u64, // 8
    /// Time at which the price was updated. Used to check if the price is stale.
    pub last_updated_in_sec: u64, // 8
    /// If the price is not updated after the `max_update_time` below,
    /// the above price should be considered invalid.
    pub max_update_time_in_sec: u64, // 8
    /// mapping of the validator index with their stake in the above token
    pub delegations: Vec<u128>, // n * 16
    /// If the token is paused, it cannot be deposited
    pub paused: bool,
}

impl From<NewTokenPayload> for StakeToken {
    fn from(payload: NewTokenPayload) -> Self {
        StakeToken {
            address: payload.address,
            oracle_address: payload.oracle_address.clone(),
            latest_price: 0,
            last_updated_in_sec: 0,
            max_update_time_in_sec: payload.max_update_time_in_sec,
            delegations: vec![],
            paused: false,
        }
    }
}

#[account]
#[derive(Debug)]
pub struct CommonState {
    pub admin: Pubkey,
    pub whitelisted_tokens: Vec<StakeToken>,
    pub validators: Vec<Pubkey>,
    pub new_admin_proposal: Option<Pubkey>,
}

#[account]
#[derive(Debug)]
pub struct CommonStateStaking {
    pub admin: Pubkey,
    /// [Mint] of the token to be distributed.
    pub mint: Pubkey,

    pub unstaking_period: u64,

    pub whitelisted_token: Pubkey,
    /// Bump seed.
    pub bump: u8,
    pub paused_mode_1: bool,
    pub paused_mode_2: bool,
    pub new_admin_proposal: Option<Pubkey>,
}

#[account]
#[derive(Debug)]
pub struct CommonStateStakingMode1 {
    pub admin: Pubkey,
    /// [Mint] of the token to be distributed.
    pub mint: Pubkey,
    // what is the time for the very first epoch
    pub epoch_0_start_timestamp: i64,
    // how long is an epoch duration
    pub epoch_duration: u64,

    //how long is the unstaking period if user wants to unstake
    pub unstaking_period: u64,

    //how many tokens staked in active era
    pub total_staked_amount_mode_1: u64,

    pub total_staked_amount_mode_2: u64,


    //need to know to find exchange rate lsMantis to Mantis as (total_staked_mantis + total_rewards_for_mode_2) / total_supply_lsmantis
    pub total_rewards_for_mode_2: u64,

    pub exchange_rate_lsmantis_to_mantis: f64,

    //we store how many extra tokens join the staking in specific era
    pub add_amount_to_next_era_mode_1: HashMap<u64, u64>, //will be reset in submit epoch rewards by admin

    //we store how many tokens leave the staking in specific era
    pub sub_amount_from_next_era_mode_1: HashMap<u64, u64>, //will be reset in submit epoch rewards by admin

    //we store how many extra tokens join the staking in specific era
    pub add_amount_to_next_era_mode_2: HashMap<u64, u64>, //will be reset in submit epoch rewards by admin

    //we store how many tokens leave the staking in specific era
    pub sub_amount_from_next_era_mode_2: HashMap<u64, u64>, //will be reset in submit epoch rewards by admin

    

    pub whitelisted_token: Pubkey,
    /// Bump seed.
    pub bump: u8,
    pub paused_mode_1: bool,
    pub paused_mode_2: bool,
    pub new_admin_proposal: Option<Pubkey>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct EpochState {
    pub epoch_number: u64,
    pub total_stake_amount: u64,
    pub total_reward_amount: u64,

    pub total_stake_mode_2: u64,
    pub total_reward_amount_mode_2: u64,
}

#[account]
pub struct EpochsAccount {
    pub epoch_range_index: u8,
    pub last_200_epochs: Vec<EpochState>
}

impl EpochState {
    pub const LEN: usize = std::mem::size_of::<EpochState>();
}

impl CommonStateStakingMode1 {
    //todo double check
    pub const LEN: usize =
        8 + std::mem::size_of::<CommonStateStakingMode1>() + EpochState::LEN * 200;
}

impl CommonStateStaking {
    pub const LEN: usize = 8 + std::mem::size_of::<CommonStateStaking>();
}

/// Holds whether or not a claimant has claimed tokens.
#[account]
#[derive(Default)]
pub struct StakeState {
    /// Authority that staked the tokens.
    pub staker: Pubkey,
    /// list on stake: when and how many token staked
    /// this field need to keep track of total share of staker in the total stake for each epoch
    pub stake_list: Vec<StakerState>,
    /// list on unstake: when and how many token unstaked
    /// this field need to keep track of unstake queue to let user unstake only after unstaking period
    pub unstake_list: Vec<StakerState>,

    // claim instruction timestamp. once it claim all rewards then need to store only last claim timestamp
    pub claim_timestamp: Option<i64>,
}

#[account]
#[derive(Default)]
pub struct LSTStakeState {
    /// Authority that staked the tokens.
    pub staker: Pubkey,
    /// list on unstake: when and how many token unstaked
    /// this field need to keep track of unstake queue to let user unstake only after unstaking period
    pub unstake_list: Vec<StakerState>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct StakerState {
    pub timestamp: i64,
    pub amount: u64,
}

impl StakeState {
    pub const LEN: usize = 8 + std::mem::size_of::<StakeState>();
}

pub fn to_epoch_index(timestamp: i64, epoch_0_start_timestamp: i64, epoch_duration: u64) -> u64 {
    ((timestamp - epoch_0_start_timestamp) / epoch_duration as i64) as u64
}

#[error_code]
pub enum ErrorCodes {
    #[msg("No proposed admin")]
    NoProposedAdmin,
    #[msg("Signer is not the proposed admin")]
    ConstraintSigner,
    #[msg("Only whitelisted tokens can be deposited")]
    InvalidTokenMint,
    #[msg("Not enough receipt token to withdraw")]
    NotEnoughReceiptTokensToWithdraw,
    #[msg("Not enough tokens to stake")]
    NotEnoughTokensToStake,
    #[msg("Token is already whitelisted")]
    TokenAlreadyWhitelisted,
    #[msg("Validator is already added")]
    ValidatorAlreadyAdded,
    #[msg("Oracle address not found. Maybe its price doesnt need to be updated?")]
    OracleAddressNotFound,
    #[msg("The oracle price has not been updated yet")]
    PriceTooStale,
    #[msg("The token list in the instruction argument contain duplicates")]
    TokenListContainDuplicates,
    #[msg("The validator list in the instruction argument contain duplicates")]
    ValidatorListContainDuplicates,
    #[msg("Deposit for the token is paused")]
    TokenDepositIsPaused,

    #[msg("Stake list full, claim to make space for new stake")]
    StakeListFull,
    #[msg("Not enough stake to withdraw")]
    NotEnoughStakeToWithdraw,

    #[msg("Claim rewards before unstake")]
    ClaimRewardsBeforeUnstake,

    #[msg("Invalid epoch index")]
    InvalidEpochIndex,

    #[msg("Epoch already submitted")]
    EpochAlreadySubmitted,

    #[msg("Not enough stake to rebond")]
    NotEnoughUnstakeToRebond,

    #[msg("Epoch account does not submitted")]
    EpochAccountDoesNotSubmitted,

    #[msg("Account validation failed for epoch account")]
    AccountValidationFailedForEpochsAccount,

    #[msg("Math error")]
    MathError,

    #[msg("Claim not allowed for zero epoch index")]
    ClaimNotAllowedForZeroEpochIndex
}

pub(crate) fn validate_remaining_accounts(
    accounts: &[AccountInfo<'_>],
    program_id: &Pubkey,
    epoch_range_index: u8,
    index: usize,
) -> Result<()> {
    // Chain account
    let seeds = [EPOCH_SEED, &[epoch_range_index]];
    let seeds = seeds.as_ref();

    let (storage_account, _bump) =
        Pubkey::find_program_address(seeds, program_id);
    if &storage_account != accounts[index].key && accounts[index].is_writable {
        return Err(error!(ErrorCodes::AccountValidationFailedForEpochsAccount));
    }
    Ok(())
}
