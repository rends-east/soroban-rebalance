//! Drift-band strategy: keep liquidity in a symmetric band around price, and
//! re-center only when price drifts toward an edge (and the cooldown elapsed).
//!
//! ```text
//!   price inside the inner band         price drifts past the threshold
//!   ┌──────────────────────────┐        ┌──────────────────────────┐
//!   │ lower    •price     upper │   ->   │ lower             upper • │ -> rebalance
//!   └──────────────────────────┘        └──────────────────────────┘
//!        hold (no-op)                         shift band to re-center
//! ```

const BPS_DENOMINATOR: i128 = 10_000;

/// Symmetric target band `[price*(1-hw), price*(1+hw)]` for a half-width in bps.
pub(crate) fn target_band(price: i128, half_width_bps: u32) -> (i128, i128) {
    let hw = half_width_bps as i128;
    let lower = price * (BPS_DENOMINATOR - hw) / BPS_DENOMINATOR;
    let upper = price * (BPS_DENOMINATOR + hw) / BPS_DENOMINATOR;
    (lower, upper)
}

/// True when price has drifted within `drift_threshold_bps` of either edge of
/// the active band (or the band is degenerate), warranting a rebalance.
pub(crate) fn needs_rebalance(
    price: i128,
    lower: i128,
    upper: i128,
    drift_threshold_bps: u32,
) -> bool {
    if upper <= lower {
        return true;
    }
    let width = upper - lower;
    let threshold = width * (drift_threshold_bps as i128) / BPS_DENOMINATOR;
    price <= lower + threshold || price >= upper - threshold
}

/// True while the anti-churn cooldown is still in effect.
pub(crate) fn in_cooldown(now: u64, last_rebalanced: u64, cooldown: u64) -> bool {
    now < last_rebalanced.saturating_add(cooldown)
}
