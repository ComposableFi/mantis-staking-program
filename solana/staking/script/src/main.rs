use std::rc::Rc;
use std::str::FromStr;

use anchor_client::solana_client::rpc_client::RpcClient;
use anchor_client::solana_client::rpc_config::RpcSendTransactionConfig;
use anchor_client::solana_sdk::commitment_config::CommitmentConfig;
use anchor_client::solana_sdk::pubkey::Pubkey;
use anchor_client::solana_sdk::signature::{Keypair, Signer};
use anchor_client::{Client, Cluster};
use anchor_client::solana_sdk::transaction::Transaction;
use anchor_lang::solana_program;
use anyhow::Result;
use bs58;
use dotenv::dotenv;

use spl_associated_token_account::get_associated_token_address;
use staking::accounts::InitializeStakingMode1;
use staking::accounts::UpdateStakingParams;
use staking::accounts::DepositStakingMode1;

use staking::instruction::{InitializeStaking, UpdateUnbondingPeriodStaking};
use staking::instruction::DepositAndStakeMode1;
use staking::{STAKE_STATUS};

pub const COMMON_SEED: &[u8] = b"common";
pub const EPOCH_SEED: &[u8] = b"epoch";
pub const ESCROW_SEED: &[u8] = b"escrow";
pub const REWARD_SEED: &[u8] = b"reward";

fn _simulate_tx(client: RpcClient, transaction: Transaction) {
    // Simulate the transaction
    let simulation_result = client
        .simulate_transaction(
            &transaction,
        )
        .expect("Failed to simulate transaction");
    println!("Simulation logs: {:?}", simulation_result);
    
    // Print the result
    if let Some(logs) = simulation_result.value.logs {
        println!("Simulation logs:");
        for log in logs {
            println!("{}", log);
        }
    } else {
        println!("No logs returned from simulation.");
    }
}

pub fn get_function_hash(namespace: &str, name: &str) -> [u8; 8] {
    let preimage = format!("{}:{}", namespace, name);
    let mut sighash = [0u8; 8];
    sighash.copy_from_slice(&solana_program::hash::hash(preimage.as_bytes()).to_bytes()[..8]);
    sighash
}

fn main() -> Result<()> {
    update_unbonding_period_staking()
}

fn main2() -> Result<()> {
    // let hash = get_function_hash("global", "unbond_staking_stop_vesting_mode_1");
    // println!("Hash: {:?}", hash);
    // panic!("Done");



    dotenv().ok();

    let env_whitelist_mint = std::env::var("WHITELIST_MINT").expect("WHITELIST_MINT must be set.");
    let env_siner_private_key = std::env::var("SIGNER_PRIV_KEY").expect("SIGNER_PRIV_KEY must be set.");
    let env_solana_rpc = std::env::var("SOLANA_RPC_URL").expect("SOLANA_RPC_URL must be set.");
    let env_program_id = std::env::var("STAKING_PROGRAM_ID").expect("STAKING_PROGRAM_ID must be set.");

    let token_mint_key = Pubkey::from_str(&env_whitelist_mint).unwrap();
    let private_key_bytes = bs58::decode(env_siner_private_key).into_vec()?;

    let authority = Rc::new(Keypair::from_bytes(&private_key_bytes)?);
    println!("This is pubkey {}", authority.pubkey().to_string());

    let program_id: Pubkey = Pubkey::from_str(&env_program_id).unwrap();

    let client = Client::new_with_options(
        Cluster::from_str(&env_solana_rpc).unwrap(),// Cluster::Localnet,
        authority.clone(),
        CommitmentConfig::processed(),
    );
    let program = client.program(program_id).unwrap();

    let sol_rpc_client = program.rpc();
    // let _airdrop_signature =
    //     airdrop(&sol_rpc_client, authority.pubkey(), lamports);

    let common_state =
        Pubkey::find_program_address(&[COMMON_SEED], &program_id).0;
        
    /*
     * Initializing the program
     */
    println!("\nInitializing the program");

    let reward_token_account = Pubkey::find_program_address(
        &[ESCROW_SEED, &token_mint_key.to_bytes()],
        &program_id,
    )
    .0;
    
    let staker_token_account = get_associated_token_address(
        &authority.pubkey(),
        &token_mint_key,
    );;



    let stake_status = Pubkey::find_program_address(
        &[STAKE_STATUS, &authority.pubkey().as_ref(), common_state.as_ref()],
        &program_id,
    )
    .0;


    let unstaking_period = 3600 * 24 * 10; // 10 days
    let epoch_0_start_timestamp_sec = 1740555334; //Wed Feb 26 2025 07:35:34 GMT+0000
    let epoch_duration = 3600 * 24 * 5; // 5 days

    let tx = program
        .request()
        .accounts(DepositStakingMode1 {
            // admin: authority.pubkey(),
            // mint: token_mint_key,
            // reward_token_account,
            common_state,
            staker: authority.pubkey(),
            staker_token_account: staker_token_account,
            token_mint: token_mint_key,
            escrow_token_account: reward_token_account,
            fee_payer: authority.pubkey(),
            stake_status: stake_status,
            token_program: anchor_spl::token::ID,
            associated_token_program: anchor_spl::associated_token::ID,
            system_program: solana_program::system_program::ID,
        })
        .args(DepositAndStakeMode1 {
            amount: 100000,
        })
        .payer(authority.clone())
        .signer(&*authority)
        // .signed_transaction();
        .send_with_spinner_and_config(RpcSendTransactionConfig {
            skip_preflight: true,
            ..Default::default()
        })?;


    // _simulate_tx(sol_rpc_client, tx.unwrap());
    println!("  Signature: {}", tx);

    Ok(())
}

fn update_unbonding_period_staking() -> Result<()> {
    dotenv().ok();

    let env_whitelist_mint = std::env::var("WHITELIST_MINT").expect("WHITELIST_MINT must be set.");
    let env_siner_private_key = std::env::var("SIGNER_PRIV_KEY").expect("SIGNER_PRIV_KEY must be set.");
    let env_solana_rpc = std::env::var("SOLANA_RPC_URL").expect("SOLANA_RPC_URL must be set.");
    let env_program_id = std::env::var("STAKING_PROGRAM_ID").expect("STAKING_PROGRAM_ID must be set.");

    let token_mint_key = Pubkey::from_str(&env_whitelist_mint).unwrap();
    let private_key_bytes = bs58::decode(env_siner_private_key).into_vec()?;

    let authority = Rc::new(Keypair::from_bytes(&private_key_bytes)?);
    println!("This is pubkey {}", authority.pubkey().to_string());

    let program_id: Pubkey = Pubkey::from_str(&env_program_id).unwrap();

    let client = Client::new_with_options(
        Cluster::from_str(&env_solana_rpc).unwrap(),// Cluster::Localnet,
        authority.clone(),
        CommitmentConfig::processed(),
    );
    let program = client.program(program_id).unwrap();

    let sol_rpc_client = program.rpc();

    let common_state =
        Pubkey::find_program_address(&[COMMON_SEED], &program_id).0;
        
    let tx = program
        .request()
        .accounts(UpdateStakingParams {
            common_state,
            admin: authority.pubkey(),
        })
        .args(UpdateUnbondingPeriodStaking {
            unstaking_period: 3600 * 24 * 7, // 7 days
        })
        .payer(authority.clone())
        .signer(&*authority)
        // .signed_transaction();
        .send_with_spinner_and_config(RpcSendTransactionConfig {
            skip_preflight: true,
            ..Default::default()
        })?;


    println!("  Signature: {}", tx);

    Ok(())
}

fn main__xxx() -> Result<()> {
    dotenv().ok();

    let env_whitelist_mint = std::env::var("WHITELIST_MINT").expect("WHITELIST_MINT must be set.");
    let env_siner_private_key = std::env::var("SIGNER_PRIV_KEY").expect("SIGNER_PRIV_KEY must be set.");
    let env_solana_rpc = std::env::var("SOLANA_RPC_URL").expect("SOLANA_RPC_URL must be set.");
    let env_program_id = std::env::var("STAKING_PROGRAM_ID").expect("STAKING_PROGRAM_ID must be set.");
    let env_vesting_program_id = std::env::var("VESTING_PROGRAM_ID").expect("VESTING_PROGRAM_ID must be set.");

    let token_mint_key = Pubkey::from_str(&env_whitelist_mint).unwrap();
    let private_key_bytes = bs58::decode(env_siner_private_key).into_vec()?;

    let authority = Rc::new(Keypair::from_bytes(&private_key_bytes)?);
    println!("This is pubkey {}", authority.pubkey().to_string());

    let program_id: Pubkey = Pubkey::from_str(&env_program_id).unwrap();
    let vesting_program_id: Pubkey = Pubkey::from_str(&env_vesting_program_id).unwrap();

    let client = Client::new_with_options(
        Cluster::from_str(&env_solana_rpc).unwrap(),// Cluster::Localnet,
        authority.clone(),
        CommitmentConfig::processed(),
    );
    let program = client.program(program_id).unwrap();

    let sol_rpc_client = program.rpc();
    // let _airdrop_signature =
    //     airdrop(&sol_rpc_client, authority.pubkey(), lamports);

    let common_state =
        Pubkey::find_program_address(&[COMMON_SEED], &program_id).0;
        
    /*
     * Initializing the program
     */
    println!("\nInitializing the program");

    let reward_token_account = Pubkey::find_program_address(
        &[ESCROW_SEED, &token_mint_key.to_bytes()],
        &program_id,
    )
    .0;

    let unstaking_period = 3600 * 24 * 1; // 7 days
    let unstaking_period_5_mins = 5;
    let epoch_0_start_timestamp_sec = 1739284050;
    // let timestamp_now_sec = 
    let epoch_duration = 3600 * 1; // 1 hour

    let tx = program
        .request()
        .accounts(InitializeStakingMode1 {
            admin: authority.pubkey(),
            mint: token_mint_key,
            reward_token_account,
            common_state,
            token_program: anchor_spl::token::ID,
            associated_token_program: anchor_spl::associated_token::ID,
            system_program: solana_program::system_program::ID,
        })
        .args(InitializeStaking {
            whitelisted_token: token_mint_key,
            paused: false,
            unstaking_period: unstaking_period_5_mins,
            epoch_0_start_timestamp_sec,
            epoch_duration,
            vesting_program: Some(vesting_program_id)
        })
        .payer(authority.clone())
        .signer(&*authority)
        // .signed_transaction();
        .send_with_spinner_and_config(RpcSendTransactionConfig {
            skip_preflight: true,
            ..Default::default()
        })?;


    // _simulate_tx(sol_rpc_client, tx.unwrap());
    println!("  Signature: {}", tx);

    Ok(())
}