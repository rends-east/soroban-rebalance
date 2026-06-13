//! Reflector oracle client surface (SEP-40 style). Method names / shapes are
//! pinned against the live Reflector ABI at integration time.

use soroban_sdk::{contractclient, contracttype, Address, Env, Symbol};

/// Asset identifier accepted by Reflector feeds.
#[contracttype]
#[derive(Clone)]
pub enum Asset {
    Stellar(Address),
    Other(Symbol),
}

/// A raw price reading from Reflector (price at its native decimals).
#[contracttype]
#[derive(Clone)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
}

#[contractclient(name = "ReflectorClient")]
pub trait Reflector {
    /// Latest price for `asset`, or `None` if the feed has no data.
    fn lastprice(env: Env, asset: Asset) -> Option<PriceData>;
    /// Number of decimals the feed prices are reported in.
    fn decimals(env: Env) -> u32;
}
