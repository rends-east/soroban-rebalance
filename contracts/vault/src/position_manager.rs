//! Owns the lifecycle of the Aquarius concentrated-liquidity position:
//! opening, re-centering, fee collection, and valuation.
//!
//! ```text
//!   set_range(lower, upper)
//!        │
//!        ├─▶ withdraw existing liquidity (if any)   ─┐
//!        ├─▶ (rebalance swap to target ratio)         │ atomic
//!        └─▶ deposit into [lower, upper] on the pool ─┘
//! ```

use soroban_sdk::{panic_with_error, Env};

use crate::error::Error;
use crate::types::Position;

/// Close the current range (if any) and mint a fresh position in
/// `[lower_tick, upper_tick]`. Returns the new position record.
pub(crate) fn set_range(env: &Env, lower_tick: i128, upper_tick: i128) -> Position {
    let _ = (lower_tick, upper_tick);
    // TODO(aquarius): PoolClient::withdraw current liquidity, rebalance asset
    // ratio for the new band, PoolClient::deposit into [lower, upper].
    panic_with_error!(env, Error::NotImplemented)
}

/// Collect accrued swap fees from the position. Returns `(fee_a, fee_b)`.
pub(crate) fn collect_fees(env: &Env) -> (i128, i128) {
    // TODO(aquarius): claim accrued swap fees per the pool's interface.
    panic_with_error!(env, Error::NotImplemented)
}

/// Value of the current position, quoted in `token_b`, using the OracleAdapter.
pub(crate) fn position_value(env: &Env) -> i128 {
    // TODO(aquarius+oracle): compute amounts at the current tick and value them
    // with the normalized oracle price.
    panic_with_error!(env, Error::NotImplemented)
}
