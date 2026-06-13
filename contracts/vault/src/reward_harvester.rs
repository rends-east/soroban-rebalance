//! Auto-compound pipeline.
//!
//! ```text
//!   claim AQUA ───┐
//!   collect fees ─┼─▶ swap to pool assets (router, out_min) ─▶ add to position
//!   idle balance ─┘            slippage bound enforced
//! ```

use soroban_sdk::{panic_with_error, Address, Env};

use crate::error::Error;

/// Claim rewards + fees, take the performance fee, convert the remainder, and
/// reinvest into the position.
pub(crate) fn harvest(env: &Env, caller: &Address) {
    let _ = caller;
    // TODO(rewards): PoolClient::claim AQUA + position_manager::collect_fees,
    // take the performance fee via fee_module, then swap the remainder through
    // RouterClient with `out_min` derived from RiskParams.max_price_impact_bps,
    // and finally reinvest via position_manager.
    panic_with_error!(env, Error::NotImplemented)
}
