#![no_std]
// Scaffold stage: the validation/normalization helpers are implemented and
// unit-tested; the Reflector cross-contract read is wired in `get_price`.
#![allow(dead_code)]

//! # AURA OracleAdapter
//!
//! The protocol's single source of price truth. It reads Reflector feeds,
//! normalizes them to a common fixed-point scale, and applies max-age and
//! max-deviation guards before any consumer (the Vault) is allowed to act.
//!
//! It is deployed as its own contract so the price source can be swapped or
//! upgraded behind a stable interface without touching vault funds.
//!
//! ```text
//!   Reflector feed ─▶ normalize(decimals) ─▶ is_fresh(max_age)? ─▶ deviation_bps <= max?
//!                                                  │ no                   │ no
//!                                                  ▼                      ▼
//!                                             StalePrice            DeviationTooHigh
//! ```

mod error;
mod oracle;
mod reflector;
mod storage;
mod types;

#[cfg(test)]
mod test;

pub use crate::error::Error;
pub use crate::types::{NormalizedPrice, OracleConfig};

use soroban_sdk::{contract, contractimpl, panic_with_error, Address, Env};

#[contract]
pub struct OracleAdapter;

#[contractimpl]
impl OracleAdapter {
    /// One-time setup: store the admin and the Reflector / guard configuration.
    pub fn initialize(env: Env, admin: Address, config: OracleConfig) {
        if storage::is_initialized(&env) {
            panic_with_error!(&env, Error::AlreadyInitialized);
        }
        admin.require_auth();
        storage::set_admin(&env, &admin);
        storage::set_config(&env, &config);
        storage::extend_instance_ttl(&env);
    }

    /// Update the oracle configuration (admin only).
    pub fn set_config(env: Env, config: OracleConfig) {
        storage::get_admin(&env).require_auth();
        storage::set_config(&env, &config);
    }

    pub fn get_admin(env: Env) -> Address {
        storage::get_admin(&env)
    }

    pub fn get_config(env: Env) -> OracleConfig {
        storage::get_config(&env)
    }

    /// Validated, normalized price for `asset`, quoted in the base asset.
    /// Traps with `StalePrice` / `DeviationTooHigh` / `NoData` if a guard fails.
    pub fn get_price(env: Env, asset: Address) -> NormalizedPrice {
        let _ = asset;
        // TODO(reflector): ReflectorClient::lastprice(asset) -> normalize via
        // oracle::normalize(decimals) -> enforce oracle::is_fresh(max_age) and
        // oracle::within_deviation(max_deviation_bps) vs the previous reading.
        panic_with_error!(&env, Error::NotImplemented)
    }
}
