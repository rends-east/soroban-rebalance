//! Share issuance / redemption and the underlying-value accounting.
//!
//! Shares represent a pro-rata claim on the vault's total value, which is the
//! value of the concentrated position plus any idle (uninvested) balances.

use soroban_sdk::{panic_with_error, Address, Env};

use crate::error::Error;
use crate::risk_guard;

/// Shares minted for a deposit, pro-rata to the value added.
///
/// ```text
/// total_shares == 0   ->  shares = deposit_value           (bootstrap 1:1)
/// otherwise           ->  shares = deposit_value * total_shares / total_value
/// ```
pub(crate) fn shares_for_deposit(
    deposit_value: i128,
    total_value: i128,
    total_shares: i128,
) -> i128 {
    if total_shares == 0 || total_value == 0 {
        deposit_value
    } else {
        deposit_value * total_shares / total_value
    }
}

/// Underlying value owed when redeeming `shares`.
pub(crate) fn assets_for_shares(shares: i128, total_shares: i128, total_value: i128) -> i128 {
    if total_shares == 0 {
        0
    } else {
        shares * total_value / total_shares
    }
}

pub(crate) fn deposit(env: &Env, from: &Address, amount_a: i128, amount_b: i128) -> i128 {
    if amount_a <= 0 && amount_b <= 0 {
        panic_with_error!(env, Error::ZeroAmount);
    }
    risk_guard::require_can_deposit(env);
    // Notional placeholder until the deposited assets are valued via the oracle.
    risk_guard::check_deposit_limit(env, amount_a + amount_b);
    let _ = from;

    // TODO(position): transfer token_a / token_b in, deploy them into the
    // Aquarius position, value the deployed amount through the OracleAdapter,
    // then mint `shares_for_deposit(value, total_value(env), total_shares)` to
    // `from` and persist the new totals.
    panic_with_error!(env, Error::NotImplemented)
}

pub(crate) fn withdraw(env: &Env, from: &Address, shares: i128) -> (i128, i128) {
    if shares <= 0 {
        panic_with_error!(env, Error::ZeroAmount);
    }
    risk_guard::require_can_withdraw(env);
    let _ = from;

    // TODO(position): burn `shares`, pull the pro-rata slice of liquidity out
    // of the Aquarius position via position_manager, and transfer the assets
    // back to `from`.
    panic_with_error!(env, Error::NotImplemented)
}

/// Total value backing the shares: position value + idle balances.
pub(crate) fn total_value(env: &Env) -> i128 {
    // TODO(position): position_manager::position_value(env) + idle token
    // balances held by the contract.
    panic_with_error!(env, Error::NotImplemented)
}
