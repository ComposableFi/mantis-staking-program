export type RestakingV2 = {
  "version": "0.1.0",
  "name": "restaking_v2",
  "instructions": [
    {
      "name": "initializeStaking",
      "docs": [
        "Initializes the staking program.",
        "Non liquid staking version enabled from the beginning",
        "Possible to enable liquid staking in update pause flag instruction"
      ],
      "accounts": [
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "mint",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The mint to distribute."
          ]
        },
        {
          "name": "rewardTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "associatedTokenProgram",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The [Associated Token] program."
          ]
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The [Token] program."
          ]
        }
      ],
      "args": [
        {
          "name": "whitelistedToken",
          "type": "publicKey"
        },
        {
          "name": "paused",
          "type": "bool"
        },
        {
          "name": "unstakingPeriod",
          "type": "u64"
        },
        {
          "name": "epoch0StartTimestampSec",
          "type": "i64"
        },
        {
          "name": "epochDuration",
          "type": "u64"
        }
      ]
    },
    {
      "name": "depositStakingMode2",
      "docs": [
        "Deposit tokens in the escrow and mint receipt tokens to the staker according to the exchange rate.",
        "Upadte global state PDA hashmap that next era will have extra stake. will be applied in the admin instruction 'submit_epoch_rewards_by_admin_both_mode'",
        "Fails if",
        "- token to be staked is not whitelisted",
        "- staker does not have enough tokens"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "feePayer",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "receiptTokenMint",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakerReceiptTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "associatedTokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "depositAndStakeMode1",
      "docs": [
        "Deposit tokens in the escrow and update the staker PDA with the new entry (amount, timestamp).",
        "Also updates hashmap of common state PDA that next epoch will have extra stake. will be applied in the admin instruction 'submit_epoch_rewards_by_admin_both_mode'",
        "Fails if",
        "- token to be staked is not whitelisted",
        "- staker does not have enough tokens"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "feePayer",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "associatedTokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "depositAndStakeAndVestMode1",
      "docs": [
        "Deposit tokens in the escrow and update the staker PDA with the new entry (amount, timestamp).",
        "Also updates hashmap of common state PDA that next epoch will have extra stake. will be applied in the admin instruction 'submit_epoch_rewards_by_admin_both_mode'",
        "Fails if",
        "- token to be staked is not whitelisted",
        "- staker does not have enough tokens"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "feePayer",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "associatedTokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "instruction",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The Instructions sysvar.",
            "",
            "performs the validation so this is safe even if we don’t check the",
            "address.  Nonetheless, the account is checked at each use."
          ]
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "unbondStakingMode2",
      "docs": [
        "Leave tokens in the escrow and burn receipt tokens while updating the the staker PDA with the new unbond entry (amount, timestamp).",
        "User need to wait for unstaking period to withdraw tokens",
        "Fails if",
        "- staker does not have enough receipt tokens to burn"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "receiptTokenMint",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakerReceiptTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "withdrawStakingMode2",
      "docs": [
        "Withdraw tokens from the escrow",
        "Fails if",
        "- staker does not have any unbonded tokens"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "receiptTokenMint",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakerReceiptTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": []
    },
    {
      "name": "unbondStakingMode1",
      "docs": [
        "Update user stake list with new unbond entry (amount, timestamp).",
        "User need to wait for unstaking period to withdraw tokens",
        "Fails if",
        "- staker does not have enough stake to unbond",
        "- staker did not claim rewards before unbonding in current epoch"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "unbondStakingStopVestingMode1",
      "docs": [
        "Update user stake list with new unbond entry (amount, timestamp).",
        "User need to wait for unstaking period to withdraw tokens",
        "Fails if",
        "- staker does not have enough stake to unbond",
        "- staker did not claim rewards before unbonding in current epoch"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "instruction",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The Instructions sysvar.",
            "",
            "performs the validation so this is safe even if we don’t check the",
            "address.  Nonetheless, the account is checked at each use."
          ]
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "rebondStakingMode1",
      "docs": [
        "Update user stake list with new rebond entry (amount, timestamp).",
        "This instruction is useeful to rebond stake that was in unbonding state during unstaking period.",
        "Fails if",
        "- staker does not have enough stake to unbond",
        "- staker did not claim rewards before unbonding in current epoch"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "withdrawUnbondedStakeMode1",
      "docs": [
        "Withdraw already unbonded tokens from the escrow after unstaking period",
        "Fails if",
        "- staker does not have any unbonded tokens that are ready to withdraw"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": []
    },
    {
      "name": "claimRewardsMode1",
      "docs": [
        "Claim rewards in non liquid staking version",
        "Fails if",
        "- stakers tried to claim rewards during epoch 0",
        "- no rewards to claim"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "rewardTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": []
    },
    {
      "name": "submitEpochRewardsByAdminBothMode",
      "docs": [
        "This instruction is only for admin. Admin should submit rewards for current epoch after epoch started.",
        "Update rewards both version of staking: with/without liquid staking.",
        "Find the amount of tokens that joined or left from receiving rewards in the current epoch.",
        "Applied previous epoch exchange rate and calculate new exchange rate for liquid staking version.",
        "Create and EpochsAccount if needed and store in EpochsAccount PDA the rewards for the epoch.",
        "EpochsAccount is a list of 200 epochs. Each epoch has total reward amount and total stake amount in both version of staking.",
        "Fails if",
        "- if epoch range range index is not correct. for example (Epochs 0-200: index 0, Epochs 201-400: index 1, etc)",
        "- already submitted rewards for the epoch"
      ],
      "accounts": [
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "epochsAccountState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "adminTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "rewardTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "lsTokenMint",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The [Token] program."
          ]
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "epochIndex",
          "type": "u64"
        },
        {
          "name": "epochRewards",
          "type": "u64"
        },
        {
          "name": "epochRangeIndex",
          "type": "u8"
        }
      ]
    },
    {
      "name": "changeAdminProposal",
      "docs": [
        "Updating admin proposal created by the existing admin. Admin would only be changed",
        "if the new admin accepts it in `accept_admin_change` instruction."
      ],
      "accounts": [
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "newAdmin",
          "type": "publicKey"
        }
      ]
    },
    {
      "name": "acceptAdminChange",
      "docs": [
        "Accepting new admin change signed by the proposed admin. Admin would be changed if the",
        "proposed admin calls the method. Would fail if there is no proposed admin and if the",
        "signer is not the proposed admin."
      ],
      "accounts": [
        {
          "name": "newAdmin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        }
      ],
      "args": []
    },
    {
      "name": "updateTokenWhitelistStaking",
      "docs": [
        "Whitelists new tokens",
        "",
        "This method checks if any of the new token mints which are to be whitelisted",
        "are already whitelisted. If they are the method fails to update the",
        "whitelisted token list."
      ],
      "accounts": [
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "newTokenMint",
          "type": "publicKey"
        }
      ]
    },
    {
      "name": "updateTokenPauseFlagStaking",
      "docs": [
        "Update token pause flag for both versions of staking",
        "",
        "This method for enable second mode of staking with liquid staking or disable/enable any of the modes any time.",
        "Only for admin"
      ],
      "accounts": [
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "pausedMode1",
          "type": "bool"
        },
        {
          "name": "pausedMode2",
          "type": "bool"
        }
      ]
    }
  ],
  "accounts": [
    {
      "name": "commonStateStakingMode1",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "admin",
            "type": "publicKey"
          },
          {
            "name": "mint",
            "docs": [
              "[Mint] of the token to be distributed."
            ],
            "type": "publicKey"
          },
          {
            "name": "epoch0StartTimestamp",
            "type": "i64"
          },
          {
            "name": "epochDuration",
            "type": "u64"
          },
          {
            "name": "unstakingPeriod",
            "type": "u64"
          },
          {
            "name": "totalStakedAmountMode1",
            "type": "u64"
          },
          {
            "name": "totalStakedAmountMode2",
            "type": "u64"
          },
          {
            "name": "totalRewardsForMode2",
            "type": "u64"
          },
          {
            "name": "exchangeRateLsmantisToMantis",
            "type": "f64"
          },
          {
            "name": "nextEpochRateLsmantisToMantis",
            "type": "f64"
          },
          {
            "name": "addAmountToNextEraMode1",
            "type": "u64"
          },
          {
            "name": "subAmountFromNextEraMode1",
            "type": "u64"
          },
          {
            "name": "addAmountToNextEraMode2",
            "type": "u64"
          },
          {
            "name": "subAmountFromNextEraMode2",
            "type": "u64"
          },
          {
            "name": "whitelistedToken",
            "type": "publicKey"
          },
          {
            "name": "bump",
            "docs": [
              "Bump seed."
            ],
            "type": "u8"
          },
          {
            "name": "pausedMode1",
            "type": "bool"
          },
          {
            "name": "pausedMode2",
            "type": "bool"
          },
          {
            "name": "newAdminProposal",
            "type": {
              "option": "publicKey"
            }
          }
        ]
      }
    },
    {
      "name": "epochsAccount",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "epochRangeIndex",
            "type": "u8"
          },
          {
            "name": "last200Epochs",
            "type": {
              "vec": {
                "defined": "EpochState"
              }
            }
          }
        ]
      }
    },
    {
      "name": "lstStakeState",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "staker",
            "docs": [
              "Authority that staked the tokens."
            ],
            "type": "publicKey"
          },
          {
            "name": "unstakeList",
            "docs": [
              "list on unstake: when and how many token unstaked",
              "this field need to keep track of unstake queue to let user unstake only after unstaking period"
            ],
            "type": {
              "vec": {
                "defined": "StakerState"
              }
            }
          }
        ]
      }
    },
    {
      "name": "stakeState",
      "docs": [
        "Holds whether or not a claimant has claimed tokens."
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "staker",
            "docs": [
              "Authority that staked the tokens."
            ],
            "type": "publicKey"
          },
          {
            "name": "stakeList",
            "docs": [
              "list on stake: when and how many token staked",
              "this field need to keep track of total share of staker in the total stake for each epoch"
            ],
            "type": {
              "vec": {
                "defined": "StakerState"
              }
            }
          },
          {
            "name": "unstakeList",
            "docs": [
              "list on unstake: when and how many token unstaked",
              "this field need to keep track of unstake queue to let user unstake only after unstaking period"
            ],
            "type": {
              "vec": {
                "defined": "StakerState"
              }
            }
          },
          {
            "name": "claimTimestamp",
            "type": {
              "option": "i64"
            }
          },
          {
            "name": "effectVesting",
            "type": {
              "option": "bool"
            }
          }
        ]
      }
    }
  ],
  "types": [
    {
      "name": "EpochState",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "epochNumber",
            "type": "u64"
          },
          {
            "name": "totalStakeAmount",
            "type": "u64"
          },
          {
            "name": "totalRewardAmount",
            "type": "u64"
          },
          {
            "name": "totalStakeMode2",
            "type": "u64"
          },
          {
            "name": "totalRewardAmountMode2",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "StakerState",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "timestamp",
            "type": "i64"
          },
          {
            "name": "amount",
            "type": "u64"
          }
        ]
      }
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "InvalidUnstakingPeriod",
      "msg": "UnstakingPeriod should be greater than zero and less than max period"
    },
    {
      "code": 6001,
      "name": "InvalidEpoch0StartTime",
      "msg": "Epoch0 startTimestamp should be greater than current timestamp"
    },
    {
      "code": 6002,
      "name": "InvalidEpochDuration",
      "msg": "EpochDuration should be greater than zero and less than max duration"
    },
    {
      "code": 6003,
      "name": "NoProposedAdmin",
      "msg": "No proposed admin"
    },
    {
      "code": 6004,
      "name": "ConstraintSigner",
      "msg": "Signer is not the proposed admin"
    },
    {
      "code": 6005,
      "name": "InvalidTokenMint",
      "msg": "Only whitelisted tokens can be deposited"
    },
    {
      "code": 6006,
      "name": "NotEnoughReceiptTokensToWithdraw",
      "msg": "Not enough receipt token to withdraw"
    },
    {
      "code": 6007,
      "name": "NotEnoughTokensToStake",
      "msg": "Not enough tokens to stake"
    },
    {
      "code": 6008,
      "name": "TokenAlreadyWhitelisted",
      "msg": "Token is already whitelisted"
    },
    {
      "code": 6009,
      "name": "StakingAlreadyStarted",
      "msg": "Update whitelist token mint only before staking is started"
    },
    {
      "code": 6010,
      "name": "ValidatorAlreadyAdded",
      "msg": "Validator is already added"
    },
    {
      "code": 6011,
      "name": "OracleAddressNotFound",
      "msg": "Oracle address not found. Maybe its price doesnt need to be updated?"
    },
    {
      "code": 6012,
      "name": "PriceTooStale",
      "msg": "The oracle price has not been updated yet"
    },
    {
      "code": 6013,
      "name": "TokenListContainDuplicates",
      "msg": "The token list in the instruction argument contain duplicates"
    },
    {
      "code": 6014,
      "name": "ValidatorListContainDuplicates",
      "msg": "The validator list in the instruction argument contain duplicates"
    },
    {
      "code": 6015,
      "name": "TokenDepositIsPaused",
      "msg": "Deposit for the token is paused"
    },
    {
      "code": 6016,
      "name": "StakeListFull",
      "msg": "Stake list full, claim to make space for new stake"
    },
    {
      "code": 6017,
      "name": "NotEnoughStakeToWithdraw",
      "msg": "Not enough stake to withdraw"
    },
    {
      "code": 6018,
      "name": "ClaimRewardsBeforeUnstake",
      "msg": "Claim rewards before unstake"
    },
    {
      "code": 6019,
      "name": "InvalidEpochIndex",
      "msg": "Invalid epoch index"
    },
    {
      "code": 6020,
      "name": "EpochAlreadySubmitted",
      "msg": "Epoch already submitted"
    },
    {
      "code": 6021,
      "name": "NotEnoughUnstakeToRebond",
      "msg": "Not enough stake to rebond"
    },
    {
      "code": 6022,
      "name": "EpochAccountDoesSubmitted",
      "msg": "Epoch account not submitted"
    },
    {
      "code": 6023,
      "name": "AccountValidationFailedForEpochsAccount",
      "msg": "Account validation failed for epoch account"
    },
    {
      "code": 6024,
      "name": "MathError",
      "msg": "Math error"
    },
    {
      "code": 6025,
      "name": "ClaimNotAllowedForZeroEpochIndex",
      "msg": "Claim not allowed for zero epoch index"
    },
    {
      "code": 6026,
      "name": "NoRewardsToClaim",
      "msg": "No rewards to claim"
    },
    {
      "code": 6027,
      "name": "NeedToDepositViaInstructionThatNotifyVestingContract",
      "msg": "Need to deposit via instruction that notify vesting contract"
    },
    {
      "code": 6028,
      "name": "NeedToDepositViaInstructionThatNotNotifyVestingContract",
      "msg": "Need to deposit via instruction that doesn't notify vesting contract"
    },
    {
      "code": 6029,
      "name": "NeedToUnbondViaInstructionThatNotifyVestingContract",
      "msg": "Need to unbond via instruction that notify vesting contract"
    },
    {
      "code": 6030,
      "name": "NeedToUnbondViaInstructionThatNotNotifyVestingContract",
      "msg": "Need to unbond via instruction that doesn't notify vesting contract"
    },
    {
      "code": 6031,
      "name": "TooManyEpochAccounts",
      "msg": "Too Many Epoch Accounts"
    }
  ]
};

export const IDL: RestakingV2 = {
  "version": "0.1.0",
  "name": "restaking_v2",
  "instructions": [
    {
      "name": "initializeStaking",
      "docs": [
        "Initializes the staking program.",
        "Non liquid staking version enabled from the beginning",
        "Possible to enable liquid staking in update pause flag instruction"
      ],
      "accounts": [
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "mint",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The mint to distribute."
          ]
        },
        {
          "name": "rewardTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "associatedTokenProgram",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The [Associated Token] program."
          ]
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The [Token] program."
          ]
        }
      ],
      "args": [
        {
          "name": "whitelistedToken",
          "type": "publicKey"
        },
        {
          "name": "paused",
          "type": "bool"
        },
        {
          "name": "unstakingPeriod",
          "type": "u64"
        },
        {
          "name": "epoch0StartTimestampSec",
          "type": "i64"
        },
        {
          "name": "epochDuration",
          "type": "u64"
        }
      ]
    },
    {
      "name": "depositStakingMode2",
      "docs": [
        "Deposit tokens in the escrow and mint receipt tokens to the staker according to the exchange rate.",
        "Upadte global state PDA hashmap that next era will have extra stake. will be applied in the admin instruction 'submit_epoch_rewards_by_admin_both_mode'",
        "Fails if",
        "- token to be staked is not whitelisted",
        "- staker does not have enough tokens"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "feePayer",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "receiptTokenMint",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakerReceiptTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "associatedTokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "depositAndStakeMode1",
      "docs": [
        "Deposit tokens in the escrow and update the staker PDA with the new entry (amount, timestamp).",
        "Also updates hashmap of common state PDA that next epoch will have extra stake. will be applied in the admin instruction 'submit_epoch_rewards_by_admin_both_mode'",
        "Fails if",
        "- token to be staked is not whitelisted",
        "- staker does not have enough tokens"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "feePayer",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "associatedTokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "depositAndStakeAndVestMode1",
      "docs": [
        "Deposit tokens in the escrow and update the staker PDA with the new entry (amount, timestamp).",
        "Also updates hashmap of common state PDA that next epoch will have extra stake. will be applied in the admin instruction 'submit_epoch_rewards_by_admin_both_mode'",
        "Fails if",
        "- token to be staked is not whitelisted",
        "- staker does not have enough tokens"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "feePayer",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "associatedTokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "instruction",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The Instructions sysvar.",
            "",
            "performs the validation so this is safe even if we don’t check the",
            "address.  Nonetheless, the account is checked at each use."
          ]
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "unbondStakingMode2",
      "docs": [
        "Leave tokens in the escrow and burn receipt tokens while updating the the staker PDA with the new unbond entry (amount, timestamp).",
        "User need to wait for unstaking period to withdraw tokens",
        "Fails if",
        "- staker does not have enough receipt tokens to burn"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "receiptTokenMint",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakerReceiptTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "withdrawStakingMode2",
      "docs": [
        "Withdraw tokens from the escrow",
        "Fails if",
        "- staker does not have any unbonded tokens"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "receiptTokenMint",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakerReceiptTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": []
    },
    {
      "name": "unbondStakingMode1",
      "docs": [
        "Update user stake list with new unbond entry (amount, timestamp).",
        "User need to wait for unstaking period to withdraw tokens",
        "Fails if",
        "- staker does not have enough stake to unbond",
        "- staker did not claim rewards before unbonding in current epoch"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "unbondStakingStopVestingMode1",
      "docs": [
        "Update user stake list with new unbond entry (amount, timestamp).",
        "User need to wait for unstaking period to withdraw tokens",
        "Fails if",
        "- staker does not have enough stake to unbond",
        "- staker did not claim rewards before unbonding in current epoch"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "instruction",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The Instructions sysvar.",
            "",
            "performs the validation so this is safe even if we don’t check the",
            "address.  Nonetheless, the account is checked at each use."
          ]
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "rebondStakingMode1",
      "docs": [
        "Update user stake list with new rebond entry (amount, timestamp).",
        "This instruction is useeful to rebond stake that was in unbonding state during unstaking period.",
        "Fails if",
        "- staker does not have enough stake to unbond",
        "- staker did not claim rewards before unbonding in current epoch"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "withdrawUnbondedStakeMode1",
      "docs": [
        "Withdraw already unbonded tokens from the escrow after unstaking period",
        "Fails if",
        "- staker does not have any unbonded tokens that are ready to withdraw"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "escrowTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": []
    },
    {
      "name": "claimRewardsMode1",
      "docs": [
        "Claim rewards in non liquid staking version",
        "Fails if",
        "- stakers tried to claim rewards during epoch 0",
        "- no rewards to claim"
      ],
      "accounts": [
        {
          "name": "staker",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "stakeStatus",
          "isMut": true,
          "isSigner": false,
          "docs": [
            "Stake status PDA"
          ]
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "stakerTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "rewardTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": []
    },
    {
      "name": "submitEpochRewardsByAdminBothMode",
      "docs": [
        "This instruction is only for admin. Admin should submit rewards for current epoch after epoch started.",
        "Update rewards both version of staking: with/without liquid staking.",
        "Find the amount of tokens that joined or left from receiving rewards in the current epoch.",
        "Applied previous epoch exchange rate and calculate new exchange rate for liquid staking version.",
        "Create and EpochsAccount if needed and store in EpochsAccount PDA the rewards for the epoch.",
        "EpochsAccount is a list of 200 epochs. Each epoch has total reward amount and total stake amount in both version of staking.",
        "Fails if",
        "- if epoch range range index is not correct. for example (Epochs 0-200: index 0, Epochs 201-400: index 1, etc)",
        "- already submitted rewards for the epoch"
      ],
      "accounts": [
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "epochsAccountState",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenMint",
          "isMut": false,
          "isSigner": false
        },
        {
          "name": "adminTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "rewardTokenAccount",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "lsTokenMint",
          "isMut": true,
          "isSigner": false
        },
        {
          "name": "tokenProgram",
          "isMut": false,
          "isSigner": false,
          "docs": [
            "The [Token] program."
          ]
        },
        {
          "name": "systemProgram",
          "isMut": false,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "epochIndex",
          "type": "u64"
        },
        {
          "name": "epochRewards",
          "type": "u64"
        },
        {
          "name": "epochRangeIndex",
          "type": "u8"
        }
      ]
    },
    {
      "name": "changeAdminProposal",
      "docs": [
        "Updating admin proposal created by the existing admin. Admin would only be changed",
        "if the new admin accepts it in `accept_admin_change` instruction."
      ],
      "accounts": [
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "newAdmin",
          "type": "publicKey"
        }
      ]
    },
    {
      "name": "acceptAdminChange",
      "docs": [
        "Accepting new admin change signed by the proposed admin. Admin would be changed if the",
        "proposed admin calls the method. Would fail if there is no proposed admin and if the",
        "signer is not the proposed admin."
      ],
      "accounts": [
        {
          "name": "newAdmin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        }
      ],
      "args": []
    },
    {
      "name": "updateTokenWhitelistStaking",
      "docs": [
        "Whitelists new tokens",
        "",
        "This method checks if any of the new token mints which are to be whitelisted",
        "are already whitelisted. If they are the method fails to update the",
        "whitelisted token list."
      ],
      "accounts": [
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "newTokenMint",
          "type": "publicKey"
        }
      ]
    },
    {
      "name": "updateTokenPauseFlagStaking",
      "docs": [
        "Update token pause flag for both versions of staking",
        "",
        "This method for enable second mode of staking with liquid staking or disable/enable any of the modes any time.",
        "Only for admin"
      ],
      "accounts": [
        {
          "name": "admin",
          "isMut": true,
          "isSigner": true
        },
        {
          "name": "commonState",
          "isMut": true,
          "isSigner": false
        }
      ],
      "args": [
        {
          "name": "pausedMode1",
          "type": "bool"
        },
        {
          "name": "pausedMode2",
          "type": "bool"
        }
      ]
    }
  ],
  "accounts": [
    {
      "name": "commonStateStakingMode1",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "admin",
            "type": "publicKey"
          },
          {
            "name": "mint",
            "docs": [
              "[Mint] of the token to be distributed."
            ],
            "type": "publicKey"
          },
          {
            "name": "epoch0StartTimestamp",
            "type": "i64"
          },
          {
            "name": "epochDuration",
            "type": "u64"
          },
          {
            "name": "unstakingPeriod",
            "type": "u64"
          },
          {
            "name": "totalStakedAmountMode1",
            "type": "u64"
          },
          {
            "name": "totalStakedAmountMode2",
            "type": "u64"
          },
          {
            "name": "totalRewardsForMode2",
            "type": "u64"
          },
          {
            "name": "exchangeRateLsmantisToMantis",
            "type": "f64"
          },
          {
            "name": "nextEpochRateLsmantisToMantis",
            "type": "f64"
          },
          {
            "name": "addAmountToNextEraMode1",
            "type": "u64"
          },
          {
            "name": "subAmountFromNextEraMode1",
            "type": "u64"
          },
          {
            "name": "addAmountToNextEraMode2",
            "type": "u64"
          },
          {
            "name": "subAmountFromNextEraMode2",
            "type": "u64"
          },
          {
            "name": "whitelistedToken",
            "type": "publicKey"
          },
          {
            "name": "bump",
            "docs": [
              "Bump seed."
            ],
            "type": "u8"
          },
          {
            "name": "pausedMode1",
            "type": "bool"
          },
          {
            "name": "pausedMode2",
            "type": "bool"
          },
          {
            "name": "newAdminProposal",
            "type": {
              "option": "publicKey"
            }
          }
        ]
      }
    },
    {
      "name": "epochsAccount",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "epochRangeIndex",
            "type": "u8"
          },
          {
            "name": "last200Epochs",
            "type": {
              "vec": {
                "defined": "EpochState"
              }
            }
          }
        ]
      }
    },
    {
      "name": "lstStakeState",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "staker",
            "docs": [
              "Authority that staked the tokens."
            ],
            "type": "publicKey"
          },
          {
            "name": "unstakeList",
            "docs": [
              "list on unstake: when and how many token unstaked",
              "this field need to keep track of unstake queue to let user unstake only after unstaking period"
            ],
            "type": {
              "vec": {
                "defined": "StakerState"
              }
            }
          }
        ]
      }
    },
    {
      "name": "stakeState",
      "docs": [
        "Holds whether or not a claimant has claimed tokens."
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "staker",
            "docs": [
              "Authority that staked the tokens."
            ],
            "type": "publicKey"
          },
          {
            "name": "stakeList",
            "docs": [
              "list on stake: when and how many token staked",
              "this field need to keep track of total share of staker in the total stake for each epoch"
            ],
            "type": {
              "vec": {
                "defined": "StakerState"
              }
            }
          },
          {
            "name": "unstakeList",
            "docs": [
              "list on unstake: when and how many token unstaked",
              "this field need to keep track of unstake queue to let user unstake only after unstaking period"
            ],
            "type": {
              "vec": {
                "defined": "StakerState"
              }
            }
          },
          {
            "name": "claimTimestamp",
            "type": {
              "option": "i64"
            }
          },
          {
            "name": "effectVesting",
            "type": {
              "option": "bool"
            }
          }
        ]
      }
    }
  ],
  "types": [
    {
      "name": "EpochState",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "epochNumber",
            "type": "u64"
          },
          {
            "name": "totalStakeAmount",
            "type": "u64"
          },
          {
            "name": "totalRewardAmount",
            "type": "u64"
          },
          {
            "name": "totalStakeMode2",
            "type": "u64"
          },
          {
            "name": "totalRewardAmountMode2",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "StakerState",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "timestamp",
            "type": "i64"
          },
          {
            "name": "amount",
            "type": "u64"
          }
        ]
      }
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "InvalidUnstakingPeriod",
      "msg": "UnstakingPeriod should be greater than zero and less than max period"
    },
    {
      "code": 6001,
      "name": "InvalidEpoch0StartTime",
      "msg": "Epoch0 startTimestamp should be greater than current timestamp"
    },
    {
      "code": 6002,
      "name": "InvalidEpochDuration",
      "msg": "EpochDuration should be greater than zero and less than max duration"
    },
    {
      "code": 6003,
      "name": "NoProposedAdmin",
      "msg": "No proposed admin"
    },
    {
      "code": 6004,
      "name": "ConstraintSigner",
      "msg": "Signer is not the proposed admin"
    },
    {
      "code": 6005,
      "name": "InvalidTokenMint",
      "msg": "Only whitelisted tokens can be deposited"
    },
    {
      "code": 6006,
      "name": "NotEnoughReceiptTokensToWithdraw",
      "msg": "Not enough receipt token to withdraw"
    },
    {
      "code": 6007,
      "name": "NotEnoughTokensToStake",
      "msg": "Not enough tokens to stake"
    },
    {
      "code": 6008,
      "name": "TokenAlreadyWhitelisted",
      "msg": "Token is already whitelisted"
    },
    {
      "code": 6009,
      "name": "StakingAlreadyStarted",
      "msg": "Update whitelist token mint only before staking is started"
    },
    {
      "code": 6010,
      "name": "ValidatorAlreadyAdded",
      "msg": "Validator is already added"
    },
    {
      "code": 6011,
      "name": "OracleAddressNotFound",
      "msg": "Oracle address not found. Maybe its price doesnt need to be updated?"
    },
    {
      "code": 6012,
      "name": "PriceTooStale",
      "msg": "The oracle price has not been updated yet"
    },
    {
      "code": 6013,
      "name": "TokenListContainDuplicates",
      "msg": "The token list in the instruction argument contain duplicates"
    },
    {
      "code": 6014,
      "name": "ValidatorListContainDuplicates",
      "msg": "The validator list in the instruction argument contain duplicates"
    },
    {
      "code": 6015,
      "name": "TokenDepositIsPaused",
      "msg": "Deposit for the token is paused"
    },
    {
      "code": 6016,
      "name": "StakeListFull",
      "msg": "Stake list full, claim to make space for new stake"
    },
    {
      "code": 6017,
      "name": "NotEnoughStakeToWithdraw",
      "msg": "Not enough stake to withdraw"
    },
    {
      "code": 6018,
      "name": "ClaimRewardsBeforeUnstake",
      "msg": "Claim rewards before unstake"
    },
    {
      "code": 6019,
      "name": "InvalidEpochIndex",
      "msg": "Invalid epoch index"
    },
    {
      "code": 6020,
      "name": "EpochAlreadySubmitted",
      "msg": "Epoch already submitted"
    },
    {
      "code": 6021,
      "name": "NotEnoughUnstakeToRebond",
      "msg": "Not enough stake to rebond"
    },
    {
      "code": 6022,
      "name": "EpochAccountDoesSubmitted",
      "msg": "Epoch account not submitted"
    },
    {
      "code": 6023,
      "name": "AccountValidationFailedForEpochsAccount",
      "msg": "Account validation failed for epoch account"
    },
    {
      "code": 6024,
      "name": "MathError",
      "msg": "Math error"
    },
    {
      "code": 6025,
      "name": "ClaimNotAllowedForZeroEpochIndex",
      "msg": "Claim not allowed for zero epoch index"
    },
    {
      "code": 6026,
      "name": "NoRewardsToClaim",
      "msg": "No rewards to claim"
    },
    {
      "code": 6027,
      "name": "NeedToDepositViaInstructionThatNotifyVestingContract",
      "msg": "Need to deposit via instruction that notify vesting contract"
    },
    {
      "code": 6028,
      "name": "NeedToDepositViaInstructionThatNotNotifyVestingContract",
      "msg": "Need to deposit via instruction that doesn't notify vesting contract"
    },
    {
      "code": 6029,
      "name": "NeedToUnbondViaInstructionThatNotifyVestingContract",
      "msg": "Need to unbond via instruction that notify vesting contract"
    },
    {
      "code": 6030,
      "name": "NeedToUnbondViaInstructionThatNotNotifyVestingContract",
      "msg": "Need to unbond via instruction that doesn't notify vesting contract"
    },
    {
      "code": 6031,
      "name": "TooManyEpochAccounts",
      "msg": "Too Many Epoch Accounts"
    }
  ]
};
