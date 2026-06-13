use soroban_sdk::contracterror;

/// Contract error codes. Stable `u32` discriminants so off-chain clients can
/// map them without guessing.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,

    // Mode gating.
    NotActive = 3,
    WithdrawalsOnly = 4,
    Paused = 5,

    // Risk guards.
    TvlCapExceeded = 6,
    DepositCapExceeded = 7,
    OracleDeviationTooHigh = 8,
    PriceImpactTooHigh = 9,
    RebalanceOnCooldown = 10,
    RebalanceStepTooLarge = 11,
    InsufficientLiquidityDepth = 12,
    PoolOwnershipLimit = 13,

    // Accounting.
    ZeroAmount = 14,
    InsufficientShares = 15,
    SlippageExceeded = 16,

    /// Returned by code paths that are scaffolded but not yet implemented.
    NotImplemented = 99,
}
