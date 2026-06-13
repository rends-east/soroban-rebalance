use soroban_sdk::{contracttype, Address};

/// Integration addresses and the asset pair the vault manages.
#[contracttype]
#[derive(Clone)]
pub struct VaultConfig {
    /// First pool asset (e.g. wrapped XLM).
    pub token_a: Address,
    /// Second pool asset (e.g. USDC).
    pub token_b: Address,
    /// Aquarius concentrated-liquidity pool the vault provides liquidity to.
    pub pool: Address,
    /// AURA `OracleAdapter` contract — the single source of price truth.
    pub oracle_adapter: Address,
    /// Reward token emitted by the pool (e.g. AQUA).
    pub reward_token: Address,
    /// Soroswap-style router used to convert rewards back into pool assets.
    pub router: Address,
}

/// Drift-band strategy parameters.
#[contracttype]
#[derive(Clone)]
pub struct StrategyParams {
    /// Half-width of the active band around price, in basis points.
    pub band_half_width_bps: u32,
    /// How far price may drift toward a band edge before a rebalance is allowed.
    pub drift_threshold_bps: u32,
    /// Minimum seconds between rebalances (anti-churn).
    pub rebalance_cooldown: u64,
}

/// Economic guardrails enforced on every state-changing action.
#[contracttype]
#[derive(Clone)]
pub struct RiskParams {
    /// Hard cap on total value locked. `0` = uncapped.
    pub max_tvl: i128,
    /// Max notional a single account may deposit. `0` = uncapped.
    pub max_deposit_per_user: i128,
    /// Max fraction of the underlying pool the vault may own, in bps.
    pub pool_ownership_limit_bps: u32,
    /// Max price move a single rebalance may cross, in bps.
    pub max_rebalance_step_bps: u32,
    /// Max acceptable swap price impact for reward conversion, in bps.
    pub max_price_impact_bps: u32,
    /// Circuit-breaker threshold: max oracle-vs-pool price deviation, in bps.
    pub max_oracle_deviation_bps: u32,
    /// Minimum pool liquidity depth required to act.
    pub min_liquidity_depth: i128,
}

/// Fee configuration and management-fee accrual checkpoint.
#[contracttype]
#[derive(Clone)]
pub struct FeeConfig {
    /// Performance fee on realized yield, in bps.
    pub performance_fee_bps: u32,
    /// Annualized management fee on TVL, in bps.
    pub management_fee_bps: u32,
    /// Recipient of collected fees.
    pub fee_recipient: Address,
    /// Ledger timestamp of the last management-fee accrual.
    pub last_accrual: u64,
}

/// The vault's current concentrated-liquidity position.
#[contracttype]
#[derive(Clone)]
pub struct Position {
    pub lower_tick: i128,
    pub upper_tick: i128,
    pub liquidity: i128,
    /// Timestamp of the last rebalance, used for cooldown checks.
    pub last_rebalanced: u64,
}

/// Operating mode. Drives the on-chain circuit breaker.
///
/// ```text
///        set_mode(Paused)            set_mode(WithdrawalsOnly)
///   Active ───────────▶ Paused ◀─────────── WithdrawalsOnly
///     ▲   set_mode(Active) │                      ▲ │
///     └────────────────────┘   set_mode(Active)   │ │ deposits blocked,
///                              └───────────────────┘ │ withdrawals allowed
///                                                     ▼
/// Active: deposits + withdrawals + keeper actions.
/// WithdrawalsOnly: only withdrawals (graceful wind-down).
/// Paused: everything frozen (emergency).
/// ```
#[contracttype]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VaultMode {
    Active,
    Paused,
    WithdrawalsOnly,
}
