use anchor_lang::{event, prelude::*};

#[event]
pub struct AdminNewClaimEvent {
    /// User that claimed.
    pub claimant: Pubkey,
    /// Timestamp.
    pub timestamp: i64,

    pub amount_unlocked: u64,
    pub amount_locked: u64,
}

/// Emitted when a new claim is created.
#[event]
pub struct NewClaimEvent {
    /// User that claimed.
    pub claimant: Pubkey,
    /// Timestamp.
    pub timestamp: i64,
}

/// Emitted when a new claim is created.
#[event]
pub struct RemoveNewClaimEvent {
    /// User that claimed.
    pub claimant: Pubkey,
    /// Timestamp.
    pub timestamp: i64,
}

/// Emitted when tokens are claimed.
#[event]
pub struct ClaimedEvent {
    /// User that claimed.
    pub claimant: Pubkey,
    /// Amount of tokens to distribute.
    pub amount: u64,
}

/// Emitted when tokens are claimed.
#[event]
pub struct StakedEvent {
    /// User that claimed.
    pub claimant: Pubkey,
    /// Amount of tokens to distribute.
    pub amount: u64,
    /// Is staked.
    pub is_staked: bool,
}
