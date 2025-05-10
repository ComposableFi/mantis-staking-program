use anchor_lang::error_code;

/// Error codes.
#[error_code]
pub enum ErrorCode {
    #[msg("Incorrect ProgramId")]
    IncorrectProgramId,
    #[msg("Insufficient unlocked tokens")]
    InsufficientUnlockedTokens,
    #[msg("Deposit Start too far in future")]
    StartTooFarInFuture,
    #[msg("Invalid Merkle proof.")]
    InvalidProof,
    #[msg("Exceeded maximum claim amount")]
    ExceededMaxClaim,
    #[msg("Exceeded maximum node count")]
    MaxNodesExceeded,
    #[msg("Account is not authorized to execute this instruction")]
    Unauthorized,
    #[msg("Token account owner did not match intended owner")]
    OwnerMismatch,
    #[msg("Clawback cannot be before vesting ends")]
    ClawbackDuringVesting,
    #[msg("Attempted clawback before start")]
    ClawbackBeforeStart,
    #[msg("Clawback already claimed")]
    ClawbackAlreadyClaimed,
    #[msg("Clawback start must be at least one day after vesting end")]
    InsufficientClawbackDelay,
    #[msg("New and old Clawback receivers are identical")]
    SameClawbackReceiver,
    #[msg("New and old admin are identical")]
    SameAdmin,
    #[msg("Claim window expired")]
    ClaimExpired,
    #[msg("Claim not started yet")]
    ClaimNotStarted,
    #[msg("Arithmetic Error (overflow/underflow)")]
    ArithmeticError,
    #[msg("Start Timestamp cannot be after end Timestamp")]
    StartTimestampAfterEnd,
    #[msg("Timestamps cannot be in the past")]
    TimestampsNotInFuture,
    #[msg("Airdrop Version Mismatch")]
    InvalidVersion,

    #[msg("Insufficient unlocked tokens")]
    NothingStaked,

    #[msg("Already staked")]
    AlreadyStakedAndVestingInProgress,

    #[msg("Incorrect Mint Account")]
    IncorrentMintAccount,

    #[msg("Time window stake to vest finished")]
    TimeWindowStakeToVestFinished,

    #[msg("Time window stake to vest not started yet")]
    TimeWindowStakeToVestNotStartedYet,

    #[msg("Not enogth token to start vesting")]
    NotEnogthTokenToStakeToStartVesting,

    #[msg("Exceeded Max Stake List")]
    ExceededMaxStakeList,

    #[msg("Nothing claim back")]
    NothingClaimBack,

    #[msg("Max elements exceeded for vesting schedule")]
    MaxElementsExceededForVestingSchedule,

    #[msg("Claim already exists")]
    ClaimAlreadyExists,

    #[msg("Account validation failed for page account")]
    AccountValidationFailedForPageAccount,

    #[msg("Invalid remaining accounts length")]
    InvalidRemainingAccountsLength,

    #[msg("Claimant not found in page account")]
    ClaimantNotFoundInPageAccount,
}
