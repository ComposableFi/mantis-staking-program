use anchor_lang::{
    context::Context, prelude::*, solana_program::hash::hashv, system_program::System, Accounts,
    Key, Result,
};
use anchor_spl::{
    token,
    token::{Token, TokenAccount},
};
use jito_merkle_verify::verify;

use crate::{
    error::ErrorCode,
    state::{
        claim_status::ClaimStatus, claimed_event::NewClaimEvent,
        merkle_distributor::MerkleDistributor,
    },
};

// We need to discern between leaf and intermediate nodes to prevent trivial second
// pre-image attacks.
// https://flawed.net.nz/2018/02/21/attacking-merkle-trees-with-a-second-preimage-attack
const LEAF_PREFIX: &[u8] = &[0];

/// [merkle_distributor::new_claim] accounts.
#[derive(Accounts)]
#[instruction(page_index: u8)]  //starting from 0
pub struct ClaimNewClaim<'info> {
    /// The [MerkleDistributor].
    #[account(mut)]
    pub distributor: Account<'info, MerkleDistributor>,

    /// Claim status PDA
    #[account(
        init,
        seeds = [
            b"ClaimStatus".as_ref(),
            claimant.key().to_bytes().as_ref(),
            distributor.key().to_bytes().as_ref()
        ],
        bump,
        space = ClaimStatus::LEN,
        payer = claimant
    )]
    pub claim_status: Account<'info, ClaimStatus>,

    #[account(mut, seeds = [super::admin_new_claim::PAGE_SEED, &[page_index]],
        bump)]
    pub page_account_state: Account<'info, super::admin_new_claim::PageAccount>,

    /// Distributor ATA containing the tokens to distribute.
    #[account(
        mut,
        associated_token::mint = distributor.mint,
        associated_token::authority = distributor.key(),
        address = distributor.token_vault
    )]
    pub from: Account<'info, TokenAccount>,

    /// Account to send the claimed tokens to.
    #[account(
        mut,
        token::mint=distributor.mint,
        token::authority = claimant.key()
    )]
    pub to: Account<'info, TokenAccount>,

    /// Who is claiming the tokens.
    #[account(mut, address = to.owner @ ErrorCode::OwnerMismatch)]
    pub claimant: Signer<'info>,

    /// SPL [Token] program.
    pub token_program: Program<'info, Token>,

    /// The [System] program.
    pub system_program: Program<'info, System>,
}

/// Initializes a new claim from the [MerkleDistributor].
/// 1. Initializes claim_status
/// 2. Transfers claim_status.unlocked_amount to the claimant
/// 3. Increments total_amount_claimed by claim_status.unlocked_amount
/// CHECK:
///     1. The claim window has not expired and the distributor has not been clawed back
///     2. The claimant is the owner of the to account
///     3. Validate that the remaining accounts are correct
///     4. The claimant is present in the page account that is passed as a remaining account
#[allow(clippy::result_large_err)]
pub fn handle_claim_new_claim(
    ctx: Context<ClaimNewClaim>,
) -> Result<()> {
    let distributor = &mut ctx.accounts.distributor;

    let curr_ts = Clock::get()?.unix_timestamp;
    require!(!distributor.clawed_back, ErrorCode::ClaimExpired);

    let claimant_account = &ctx.accounts.claimant;
    
    // require!(ctx.remaining_accounts.len() >= 1, ErrorCode::InvalidRemainingAccountsLength);
    // let acc = ctx.remaining_accounts[0].clone();
    // let epochs_data = acc.data.try_borrow().expect("Expected data to be present");
    // let mut page_account: &[u8] = &epochs_data;
    // let page_account = super::PageAccount::try_deserialize(&mut page_account).expect("Failed to deserialize page account. remaining_accounts[0] should be a page account");

    // let program_id = ctx.program_id;
    // validate_remaining_accounts(
    //     &ctx.remaining_accounts,
    //     &program_id,
    //     page_account.page_index,
    // )?;

    let claimant = claimant_account.key();

    let page_account_state = &ctx.accounts.page_account_state;

    //find claimant in page account
    let claimant_vesting = page_account_state
        .vesting_schedule_200_element
        .iter()
        .find(|x| x.claimant == claimant);

    let Some(claimant_vesting) = claimant_vesting else{
        return Err(ErrorCode::ClaimantNotFoundInPageAccount.into());
    };



    let amount_locked = claimant_vesting.amount_locked;
    let amount_unlocked = claimant_vesting.amount_unlocked;

    let page_account_state = &mut ctx.accounts.page_account_state;

    //remove claimant from page account
    page_account_state.vesting_schedule_200_element.retain(|x| x.claimant != claimant);
    

    let claim_status = &mut ctx.accounts.claim_status;

    // Seed initial values
    claim_status.claimant = claimant;
    claim_status.locked_amount = amount_locked;
    claim_status.unlocked_amount = amount_unlocked;
    claim_status.locked_amount_withdrawn = 0;
    claim_status.staked_list = vec![];

    let seeds = [
        b"MerkleDistributor".as_ref(),
        &distributor.mint.to_bytes(),
        &distributor.version.to_le_bytes(),
        &[ctx.accounts.distributor.bump],
    ];

    token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token::Transfer {
                from: ctx.accounts.from.to_account_info(),
                to: ctx.accounts.to.to_account_info(),
                authority: ctx.accounts.distributor.to_account_info(),
            },
        )
        .with_signer(&[&seeds[..]]),
        claim_status.unlocked_amount,
    )?;

    let distributor = &mut ctx.accounts.distributor;
    distributor.total_amount_claimed = distributor
        .total_amount_claimed
        .checked_add(claim_status.unlocked_amount)
        .ok_or(ErrorCode::ArithmeticError)?;

    require!(
        distributor.total_amount_claimed <= distributor.max_total_claim,
        ErrorCode::ExceededMaxClaim
    );

    // Note: might get truncated, do not rely on
    msg!(
        "Created new claim with locked {} and {} unlocked with lockup start:{} end:{}",
        claim_status.locked_amount,
        claim_status.unlocked_amount,
        distributor.start_ts,
        distributor.end_ts,
    );
    emit!(NewClaimEvent {
        claimant: claimant_account.key(),
        timestamp: curr_ts
    });

    Ok(())
}




pub(crate) fn validate_remaining_accounts(
    accounts: &[AccountInfo<'_>],
    program_id: &Pubkey,
    page_index: u8,
) -> Result<()> {
    // Chain account
    let seeds = [super::admin_new_claim::PAGE_SEED, &[page_index]];
    let seeds = seeds.as_ref();

    let (storage_account, _bump) = Pubkey::find_program_address(seeds, program_id);
    if &storage_account != accounts[0].key || accounts[0].is_writable {
        return Err(error!(ErrorCode::AccountValidationFailedForPageAccount));
    }
    Ok(())
}
