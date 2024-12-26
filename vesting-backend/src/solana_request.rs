use anchor_client::solana_sdk::commitment_config::CommitmentConfig;
use anchor_client::solana_sdk::pubkey::Pubkey;
use anchor_client::solana_sdk::signature::{Keypair, Signer};
use anchor_client::{Client, Cluster};
use anchor_lang::{system_program, Key};
use anchor_spl::associated_token;
use anchor_spl::associated_token::get_associated_token_address;
use anyhow::Result;
// use rand::{distributions::Alphanumeric, Rng};
use solana_client::rpc_config::RpcSendTransactionConfig;
use solana_sdk::bs58;
use solana_sdk::compute_budget::ComputeBudgetInstruction;
use solana_sdk::pubkey;
use spl_associated_token_account::instruction;
use std::env;
use std::rc::Rc;
use std::str::FromStr;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use {
    solana_client::nonblocking::rpc_client::RpcClient,
    solana_sdk::{hash::Hash, transaction::Transaction},
};


pub fn add_new_vesting_plan_on_solana_mantis(
    wallet: Option<Rc<Keypair>>,
    client: Option<Client<Rc<Keypair>>>,
    amount_unlocked: u64,
    amount_locked: u64,
    claimant: &str,
    page_index: u8,
) {
    println!("Testing: User Cancel Intent");

    
    let wallet = if wallet.is_some() { wallet.unwrap() } else{
        let private_key_bytes =
        bs58::decode(env::var("SOLANA_KEYPAIR").expect("SOLANA_KEYPAIR must be set"))
            .into_vec()
            .expect("Failed to decode Base58 private key");

        let wallet =
            Rc::new(Keypair::from_bytes(&private_key_bytes).expect("Failed to create keypair"));
        wallet
    };

    let distributor = Pubkey::find_program_address(&[b"distributor"], &vesting::ID).0;

    let client = if client.is_some() { client.unwrap() } else {
        Client::new_with_options(
            Cluster::Devnet,
            wallet.clone(),
            CommitmentConfig::processed(),
        )
    };

    let program = client.program(vesting::ID);

    let sig = program
        .unwrap()
        .request()
        .instruction(ComputeBudgetInstruction::set_compute_unit_limit(1_000_000)) // Optional: Increase compute units if needed
        .accounts(vesting::accounts::AdminNewClaim {
            distributor: distributor,
            page_account_state: Pubkey::find_program_address(&[b"pages", &[page_index]], &vesting::ID).0,
            admin: wallet.pubkey(),
            token_program: anchor_spl::token::ID,
            system_program: solana_program::system_program::ID,
        })
        .args(vesting::instruction::AdminNewClaim {
            amount_unlocked: amount_unlocked,
            amount_locked: amount_locked,
            claimant: Pubkey::from_str(claimant).unwrap(),
            page_index: page_index,
        })
        .payer(wallet.clone())
        .signer(&*wallet)
        .send_with_spinner_and_config(RpcSendTransactionConfig {
            skip_preflight: true,
            ..Default::default()
        })
        .unwrap();

    println!("User Cancel Intent executed successfully: {}", sig);
}