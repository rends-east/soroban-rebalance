use soroban_sdk::{contracttype, Address};

/// Oracle source + guard configuration.
#[contracttype]
#[derive(Clone)]
pub struct OracleConfig {
    /// Reflector oracle contract address.
    pub reflector: Address,
    /// Asset all prices are quoted against.
    pub base_asset: Address,
    /// Maximum acceptable feed staleness, in seconds.
    pub max_age: u64,
    /// Maximum acceptable deviation between consecutive readings, in bps.
    pub max_deviation_bps: u32,
}

/// A validated price, normalized to the protocol-wide 14-decimal fixed point.
#[contracttype]
#[derive(Clone)]
pub struct NormalizedPrice {
    /// Price quoted in the base asset, scaled to 14 decimals.
    pub price: i128,
    /// Ledger timestamp the price was reported at.
    pub timestamp: u64,
}
