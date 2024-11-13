# Staking

This program was built to allow stake MANTIS tokens for anyone.

# Rewards for staking:
Admin able to call submit_epoch_rewards_by_admin transaction to deposit funds as rewards for next epoch. Epoch is the timeslot that admin specified during initiation of staking contract.

# Modes:
- Mode 1. User stake their token into the contract and staking's PDA hold users stake untill user withdraw it.
- Mode 2. (liquid staking version) User stake MANTIS and recieves back lsMANTIS based on exchange rate lsMANTIS/MANTIS

Admin can turn of/on any of this modes anytime.

Vesting/Staking connection:
Only staking mode1 (non liquid staking version) communicates with vesting contract to notify via CPI user's stake/unstake amounts.

# EpochsAccount

EpochsAccount is the PDA that correspond to specific epoch, so epochs changed each X time depends on admin settings. When admin submits rewards for each next epoch then admin also create EpochsAccount to store:
- how many rewards should be distributed to stakers of that epoch
- amount of tokens that will join as an active stakes in next epoch


# Claim rewards:

- Mode 1 (non liquid staking version) user should manually call claim_reward_mode_1 instruction to claim reward for all epochs in past that they participates as an active stakers.

- Mode 2 (liquid staking version) where 2 tokens participate in the process lsMantis and Mantis. initial lsMantis:Mantis ration is 1:1. Once Admin submit rewards for epoch the price of lsMantis going up compared to Mantis because lsMantis contains accomulative rewards for all prev epochs.

# Unstaking

- Unstaking in mode 1 (non liquid staking). User call unbond to usntake and then wait unstaking period(specified by admin during initialization process). After unstaking period user can call withdraw unbonding to recieve Mantis back.

- Mode 2 (liquid staking). User executes unbond_staking_mode_2 to burn lsMantis and only after usntaking period will be able to executues withdraw_staking_mode_2 to recieve back Mantis back.


# CPI call to vesting contract

Only mode 1 (non liquid staking) stake and unstake instractuction call update_stake CPI on vesting contract to update stake/unstake position of user. 

Stake/unstake has 2 versions:

- the version that executes CPI update_stake to notify vesting contract 

- the version that NOT executes CPI update_stake

Because some users does not participate in vesting schedules they do not need to notify vesting contact and UI are not forced to pass list of accounts of vesting contract for that user and able to call stake/unstake version that not related to vesting contract at all.



