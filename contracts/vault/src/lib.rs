#![no_std]
// Scaffold stage: pure helpers (share math, drift-band targeting, fee math,
// risk thresholds) are implemented and unit-tested. They are wired into the
// stateful entrypoints module-by-module as external protocol integrations
// land, so some are not yet referenced by a non-test build.
#![allow(dead_code)]

//! # AURA Vault
//!
//! A single deployable Soroban contract that issues vault shares, deploys the
//! pooled assets into an Aquarius concentrated-liquidity position, keeps that
//! position in range with a drift-band strategy, auto-compounds rewards, and
//! enforces risk limits on-chain.
//!
//! The contract is packaged as one WASM (no inter-contract hops for the hot
//! path) with the logic split into internal modules:
//!
//! ```text
//!                         ┌──────────────────────────────────────────┐
//!   deposit / withdraw ──▶│ vault_core      shares ⇄ underlying value │
//!            rebalance ──▶│ range_strategy  drift-band target range   │
//!                         │ position_manager Aquarius position I/O     │
//!              harvest ──▶│ reward_harvester claim + swap + compound   │
//!         every action ──▶│ risk_guard      limits, modes, breakers    │
//!                         │ fee_module      performance + mgmt fees     │
//!                         └──────────────────────────────────────────┘
//!                                  │ price reads
//!                                  ▼
//!                         OracleAdapter (separate contract)
//! ```

mod error;
mod events;
mod fee_module;
mod interface;
mod position_manager;
mod range_strategy;
mod reward_harvester;
mod risk_guard;
mod storage;
mod types;
mod vault_core;

#[cfg(test)]
mod test;

pub use crate::error::Error;
pub use crate::types::{FeeConfig, Position, RiskParams, StrategyParams, VaultConfig, VaultMode};

use soroban_sdk::{contract, contractimpl, panic_with_error, Address, Env};

#[contract]
pub struct VaultContract;

#[contractimpl]
impl VaultContract {
    /// One-time setup. Stores the admin, integration addresses, strategy /
    /// risk / fee parameters, and starts the vault in `Active` mode.
    pub fn initialize(
        env: Env,
        admin: Address,
        config: VaultConfig,
        strategy: StrategyParams,
        risk: RiskParams,
        fees: FeeConfig,
    ) {
        if storage::is_initialized(&env) {
            panic_with_error!(&env, Error::AlreadyInitialized);
        }
        admin.require_auth();

        storage::set_admin(&env, &admin);
        storage::set_config(&env, &config);
        storage::set_strategy(&env, &strategy);
        storage::set_risk(&env, &risk);
        storage::set_fees(&env, &fees);
        storage::set_mode(&env, &VaultMode::Active);
        storage::set_total_shares(&env, 0);
        storage::extend_instance_ttl(&env);

        events::initialized(&env, &admin);
    }

    // ---- user actions ----

    /// Deposit `amount_a` / `amount_b` of the two pool assets and receive vault
    /// shares pro-rata to the value added. Blocked unless mode is `Active`.
    pub fn deposit(env: Env, from: Address, amount_a: i128, amount_b: i128) -> i128 {
        from.require_auth();
        vault_core::deposit(&env, &from, amount_a, amount_b)
    }

    /// Burn `shares` and withdraw the pro-rata share of underlying assets.
    /// Allowed in `Active` and `WithdrawalsOnly` modes.
    pub fn withdraw(env: Env, from: Address, shares: i128) -> (i128, i128) {
        from.require_auth();
        vault_core::withdraw(&env, &from, shares)
    }

    // ---- keeper actions (permissionless, guarded on-chain) ----

    /// Evaluate the drift-band strategy and re-center the position if needed.
    /// Permissionless: every economic guard is enforced inside the contract,
    /// so a keeper cannot move the position outside the configured bounds.
    pub fn rebalance(env: Env) {
        risk_guard::require_active(&env);
        // TODO(strategy): read price from the OracleAdapter, evaluate
        // range_strategy::needs_rebalance + cooldown + max_rebalance_step,
        // then position_manager::set_range to the new drift band.
        panic_with_error!(&env, Error::NotImplemented)
    }

    /// Claim rewards + accrued fees, convert via the router, and reinvest into
    /// the position (auto-compound). Takes the performance fee on realized gain.
    pub fn harvest(env: Env, caller: Address) {
        caller.require_auth();
        risk_guard::require_active(&env);
        reward_harvester::harvest(&env, &caller)
    }

    // ---- admin ----

    /// Switch the operating mode (`Active` / `Paused` / `WithdrawalsOnly`).
    pub fn set_mode(env: Env, mode: VaultMode) {
        storage::get_admin(&env).require_auth();
        storage::set_mode(&env, &mode);
        events::mode_changed(&env, mode);
    }

    // ---- read-only views ----

    pub fn get_admin(env: Env) -> Address {
        storage::get_admin(&env)
    }
    pub fn get_config(env: Env) -> VaultConfig {
        storage::get_config(&env)
    }
    pub fn get_strategy(env: Env) -> StrategyParams {
        storage::get_strategy(&env)
    }
    pub fn get_risk(env: Env) -> RiskParams {
        storage::get_risk(&env)
    }
    pub fn get_fees(env: Env) -> FeeConfig {
        storage::get_fees(&env)
    }
    pub fn get_mode(env: Env) -> VaultMode {
        storage::get_mode(&env)
    }
    pub fn get_position(env: Env) -> Option<Position> {
        storage::get_position(&env)
    }
    pub fn total_shares(env: Env) -> i128 {
        storage::get_total_shares(&env)
    }
    pub fn balance_of(env: Env, owner: Address) -> i128 {
        storage::get_shares(&env, &owner)
    }
}
