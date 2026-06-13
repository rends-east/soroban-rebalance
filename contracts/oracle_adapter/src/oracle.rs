//! Pure price-validation and normalization helpers. No storage, no env — so
//! they are exhaustively unit-testable.

const BPS_DENOMINATOR: i128 = 10_000;
/// Protocol-wide fixed-point scale.
const TARGET_DECIMALS: u32 = 14;

/// True while a feed reported at `price_ts` is still within `max_age` of `now`.
pub(crate) fn is_fresh(price_ts: u64, now: u64, max_age: u64) -> bool {
    now.saturating_sub(price_ts) <= max_age
}

/// Relative deviation of `observed` from `reference`, in basis points.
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

/// True when two readings agree within `max_bps`.
pub(crate) fn within_deviation(reference: i128, observed: i128, max_bps: u32) -> bool {
    deviation_bps(reference, observed) <= max_bps
}

/// Rescale a price from `from_decimals` to the protocol-wide 14-decimal scale.
pub(crate) fn normalize(price: i128, from_decimals: u32) -> i128 {
    if from_decimals == TARGET_DECIMALS {
        price
    } else if from_decimals < TARGET_DECIMALS {
        price * 10_i128.pow(TARGET_DECIMALS - from_decimals)
    } else {
        price / 10_i128.pow(from_decimals - TARGET_DECIMALS)
    }
}
