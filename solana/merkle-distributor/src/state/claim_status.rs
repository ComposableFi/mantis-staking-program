use anchor_lang::prelude::*;

use crate::error::ErrorCode::ArithmeticError;

/// Holds whether or not a claimant has claimed tokens.
#[account]
#[derive(Default)]
pub struct ClaimStatus {
    /// Authority that claimed the tokens.
    pub claimant: Pubkey,
    /// Locked amount  
    pub locked_amount: u64,
    /// Locked amount withdrawn
    pub locked_amount_withdrawn: u64,
    /// Unlocked amount
    pub unlocked_amount: u64,

    pub staked_list: Vec<StakedItem>,
    pub unstaked_list: Vec<StakedItem>,
}

#[account]
#[derive(InitSpace)]
pub struct StakedItem{
    pub stake_timestamp_start: Option<i64>,
    pub stake_amount: u64,
    pub already_staked_duration_time: i64,
}

impl ClaimStatus {
    pub const LEN: usize = 8 + std::mem::size_of::<ClaimStatus>() + StakedItem::INIT_SPACE * 19;

    /// Returns amount withdrawable, factoring in unlocked tokens and previous withdraws.
    /// payout is difference between the amount unlocked and the amount withdrawn
    #[allow(clippy::result_large_err)]
    pub fn amount_withdrawable(
        &mut self,
        curr_ts: i64,
        start_ts: i64,
        end_ts: i64,
        duration: i64,
    ) -> Result<u64> {

        // let total_time_staked = self
        //     .stake_timestamp_start
        //     .map(|stake_ts| curr_ts.checked_sub(stake_ts).unwrap_or(0))
        //     .unwrap_or(0)
        //     .checked_add(self.already_staked_duration_time)
        //     .unwrap_or(0);


        //rewrited the above^^^ code to make code more readable and less error prone
        let mut total_amount_that_staked_enough_for_now = 0;

        for i in self.staked_list.iter_mut(){
            let mut total_time_staked = 0;
            if let Some(time_when_last_staked) = i.stake_timestamp_start{
                total_time_staked = curr_ts.checked_sub(time_when_last_staked).expect("Underflow error");
            }
            total_time_staked += i.already_staked_duration_time;

            if total_time_staked >= duration as i64 {
                total_amount_that_staked_enough_for_now += i.stake_amount;
                let extra_duration = total_time_staked - duration;
                i.stake_timestamp_start = Some(curr_ts);
                i.already_staked_duration_time = extra_duration;
            }
        }

        if total_amount_that_staked_enough_for_now == 0 {
            return Ok(0);
        }

        let percentage_to_unlock = total_amount_that_staked_enough_for_now as f64 / self.unlocked_amount as f64;
        let amount = (self.locked_amount as f64 * percentage_to_unlock) as u64;
        return Ok(amount);
    }

    /// Total amount unlocked
    /// Equal to (time_into_unlock / total_unlock_time) * locked_amount  
    /// Multiplication safety:
    ///    The maximum possible product is (2^64 -1) * (2^64 -1) = 2^128 - 2^65 + 1
    ///    which is less than 2^128 - 1 (the maximum value of a u128), meaning that
    ///    the multiplication will never overflow
    /// Truncation from u128 to u64:
    ///     Casting a u128 to a u64 will truncate the 64 higher order bits, which rounds
    ///     down from the user.
    ///     in order to avoid truncation, the final result must be less than 2^64 - 1.
    ///     Rewriting the terms, we get (time_into_unlock * locked_amount) / total_unlock_time < 2^64 - 1
    ///     We know time_into_unlock and total_unlock_time are both approximately the same size, so we can
    ///     approximate the above as:
    ///         b < 2^64 -1.
    ///     Since b is a i64, this is always true, so no truncation can occur
    #[allow(clippy::result_large_err)]
    pub fn unlocked_amount(&self, curr_ts: i64, start_ts: i64, end_ts: i64) -> Result<u64> {
        if curr_ts >= start_ts {
            if curr_ts >= end_ts {
                Ok(self.locked_amount)
            } else {
                let time_into_unlock = curr_ts.checked_sub(start_ts).ok_or(ArithmeticError)?;
                let total_unlock_time = end_ts.checked_sub(start_ts).ok_or(ArithmeticError)?;

                let amount = ((time_into_unlock as u128)
                    .checked_mul(self.locked_amount as u128)
                    .ok_or(ArithmeticError)?)
                .checked_div(total_unlock_time as u128)
                .ok_or(ArithmeticError)? as u64;

                Ok(amount)
            }
        } else {
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normal_unlocking_scenario() {
        let claim_status = ClaimStatus {
            claimant: Pubkey::new_unique(),
            locked_amount: 100,
            unlocked_amount: 0,
            locked_amount_withdrawn: 0,
            // stake_timestamp_start: None,
            // already_staked_duration_time: 0,
            staked_list: vec![],
        };
        let curr_ts = 50;
        let start_ts = 0;
        let end_ts = 100;
        assert_eq!(
            claim_status.unlocked_amount(curr_ts, start_ts, end_ts),
            Ok(50)
        );
    }

    #[test]
    fn test_proportional_unlocking() {
        let claim_status = ClaimStatus {
            claimant: Pubkey::new_unique(),
            locked_amount: 100,
            locked_amount_withdrawn: 0,
            unlocked_amount: 0,
            // stake_timestamp_start: None,
            // already_staked_duration_time: 0,
            staked_list: vec![],
        };
        let start_ts = 0;
        let end_ts = 100;

        assert_eq!(claim_status.unlocked_amount(0, start_ts, end_ts), Ok(0));
        assert_eq!(claim_status.unlocked_amount(25, start_ts, end_ts), Ok(25));
        assert_eq!(claim_status.unlocked_amount(50, start_ts, end_ts), Ok(50));
        assert_eq!(claim_status.unlocked_amount(75, start_ts, end_ts), Ok(75));
        assert_eq!(claim_status.unlocked_amount(100, start_ts, end_ts), Ok(100));
    }

    #[test]
    fn test_unlocked_amount_no_truncation() {
        // Test that even with the maximum possible values for curr_ts, start_ts, end_ts, and locked_amount,
        // the unlocked_amount function will not truncate or overflow

        let locked_amount = u64::MAX;

        // Create a ClaimStatus instance
        let claim_status = ClaimStatus {
            claimant: Pubkey::new_unique(),
            locked_amount,
            unlocked_amount: 0,
            locked_amount_withdrawn: 0,
            // stake_timestamp_start: None,
            // already_staked_duration_time: 0,
            staked_list: vec![],
        };

        // Use large values for time_into_unlock and total_unlock_time, but ensure they are within i64 range
        let start_ts = 0;
        let end_ts = i64::MAX;
        for curr_ts in [0, (end_ts - start_ts) / 2, end_ts] {
            // Calculate the expected amount without risking overflow or truncation
            let time_into_unlock = (curr_ts - start_ts) as u128;
            let total_unlock_time = (end_ts - start_ts) as u128;
            let expected_amount = (time_into_unlock * locked_amount as u128) / total_unlock_time;

            // Perform the calculation using the function
            let calculated_amount = claim_status
                .unlocked_amount(curr_ts, start_ts, end_ts)
                .unwrap();

            // Assert that the calculated amount matches the expected amount and is within u64 bounds
            assert_eq!(calculated_amount as u128, expected_amount);
            assert!(expected_amount <= u64::MAX as u128); // Ensure no truncation would occur
        }
    }

    #[test]
    fn test_unlocking_after_end_time() {
        let claim_status = ClaimStatus {
            claimant: Pubkey::new_unique(),
            locked_amount: 100,
            unlocked_amount: 0,
            locked_amount_withdrawn: 0,
            // stake_timestamp_start: None,
            // already_staked_duration_time: 0,
            staked_list: vec![],
        };
        let curr_ts = 150;
        let start_ts = 0;
        let end_ts = 100;
        assert_eq!(
            claim_status.unlocked_amount(curr_ts, start_ts, end_ts),
            Ok(100)
        );
    }

    #[test]
    fn test_division_by_zero() {
        let claim_status = ClaimStatus {
            claimant: Pubkey::new_unique(),
            locked_amount: 100,
            unlocked_amount: 0,
            locked_amount_withdrawn: 0,
            // stake_timestamp_start: None,
            // already_staked_duration_time: 0,
            staked_list: vec![],
        };
        let curr_ts = 50;
        let start_ts = 100;
        let end_ts = 100;
        assert_eq!(
            claim_status.unlocked_amount(curr_ts, start_ts, end_ts),
            Ok(0)
        );
    }

    #[test]
    fn test_start_greater_than_end() {
        let claim_status = ClaimStatus {
            locked_amount: 100,
            ..Default::default()
        };
        let start_ts = 100;
        let end_ts = 50;

        assert_eq!(claim_status.unlocked_amount(75, start_ts, end_ts), Ok(0));
    }

    #[test]
    fn test_partial_withdraw() {
        for (curr_ts, expected, locked_amount_withdrawn) in [
            (0, 0, 0),     // nothing vested, nothing to withdraw, nothing withdrawable
            (10, 0, 10),   // 1/10th vested, 1/10th withdrawn, nothing withdrawable
            (20, 0, 20),   // 2/10th vested, 2/10th withdrawn, nothing withdrawable
            (50, 0, 50),   // 5/10th vested, 5/10th withdrawn, nothing withdrawable
            (50, 25, 25),  // 5/10th vested, 2.5/10th withdrawn, 25 withdrawable
            (70, 10, 60),  // 7/10th vested, 6/10th withdrawn, 10 withdrawable
            (100, 90, 10), // 10/10th vested, 9/10th withdrawn, 10 withdrawable
            (100, 0, 100), // 10/10th vested, 10/10th withdrawn, nothing withdrawable
        ] {
            let mut claim_status = ClaimStatus {
                claimant: Pubkey::new_unique(),
                locked_amount: 100,
                unlocked_amount: 0,
                locked_amount_withdrawn,
                // stake_timestamp_start: None,
                // already_staked_duration_time: 0,
                staked_list: vec![],
            };

            assert_eq!(
                claim_status.amount_withdrawable(curr_ts, 0, 100, 0),
                Ok(expected)
            );
        }
    }
}
