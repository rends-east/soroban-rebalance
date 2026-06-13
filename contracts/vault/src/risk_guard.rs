//! On-chain risk limits, operating-mode gating, and the price-deviation
//! circuit breaker. Every state-changing entrypoint passes through here.

use soroban_sdk::{panic_with_error, Env};

use crate::error::Error;
use crate::storage;
use crate::types::VaultMode;

const BPS_DENOMINATOR: i128 = 10_000;

/// Deposits require `Active` mode.
pub(crate) fn require_can_deposit(env: &Env) {
    match storage::get_mode(env) {
        VaultMode::Active => {}
        VaultMode::WithdrawalsOnly => panic_with_error!(env, Error::WithdrawalsOnly),
        VaultMode::Paused => panic_with_error!(env, Error::Paused),
    }
}

/// Withdrawals are allowed in `Active` and `WithdrawalsOnly`, blocked in `Paused`.
pub(crate) fn require_can_withdraw(env: &Env) {
    match storage::get_mode(env) {
        VaultMode::Active | VaultMode::WithdrawalsOnly => {}
        VaultMode::Paused => panic_with_error!(env, Error::Paused),
    }
}

/// Keeper actions (rebalance / harvest) require `Active` mode.
pub(crate) fn require_active(env: &Env) {
    if storage::get_mode(env) != VaultMode::Active {
        panic_with_error!(env, Error::NotActive);
    }
}

/// Enforce the per-account deposit cap (`0` = uncapped).
pub(crate) fn check_deposit_limit(env: &Env, amount: i128) {
    let risk = storage::get_risk(env);
    if risk.max_deposit_per_user > 0 && amount > risk.max_deposit_per_user {
        panic_with_error!(env, Error::DepositCapExceeded);
    }
}

/// Relative deviation of `observed` from `reference`, in basis points.
/// Returns `u32::MAX` for a zero reference (treated as "infinitely deviated").
pub(crate) fn deviation_bps(reference: i128, observed: i128) -> u32 {
    if reference == 0 {
        return u32::MAX;
    }
    let diff = (observed - reference).abs();
    let bps = diff * BPS_DENOMINATOR / reference.abs();
    if bps > i128::from(u32::MAX) {
        u32::MAX
    } else {
        bps as u32
    }
}

/// Circuit breaker: the oracle and pool prices must agree within `max_bps`.
pub(crate) fn within_deviation(reference: i128, observed: i128, max_bps: u32) -> bool {
    deviation_bps(reference, observed) <= max_bps
}
