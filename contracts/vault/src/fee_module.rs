//! Fee math: a performance fee on realized yield and a streaming management
//! fee on assets under management.

const BPS_DENOMINATOR: i128 = 10_000;
const SECONDS_PER_YEAR: i128 = 31_536_000;

/// Performance fee, charged only on positive realized profit.
pub(crate) fn performance_fee(profit: i128, fee_bps: u32) -> i128 {
    if profit <= 0 {
        return 0;
    }
    profit * (fee_bps as i128) / BPS_DENOMINATOR
}

/// Streaming management fee: an annualized fee in bps of TVL, prorated over the
/// seconds elapsed since the last accrual.
///
/// `fee = tvl * annual_bps * elapsed / (10_000 * seconds_per_year)`
pub(crate) fn management_fee(tvl: i128, annual_bps: u32, elapsed_secs: u64) -> i128 {
    if tvl <= 0 || annual_bps == 0 || elapsed_secs == 0 {
        return 0;
    }
    tvl * (annual_bps as i128) * (elapsed_secs as i128) / (BPS_DENOMINATOR * SECONDS_PER_YEAR)
}
