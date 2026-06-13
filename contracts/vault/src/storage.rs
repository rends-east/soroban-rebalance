use soroban_sdk::{contracttype, Address, Env};

use crate::types::{FeeConfig, Position, RiskParams, StrategyParams, VaultConfig, VaultMode};

// TTL management. Soroban storage expires unless its time-to-live is extended;
// we bump the instance entry by ~30 days whenever it drops below ~29 days left.
const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Config,
    Strategy,
    Risk,
    Fees,
    Mode,
    Position,
    TotalShares,
    /// Per-account share balance.
    Shares(Address),
}

pub(crate) fn is_initialized(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Admin)
}

pub(crate) fn extend_instance_ttl(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

// ---- instance config (small, read on every call) ----

pub(crate) fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
}
pub(crate) fn get_admin(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::Admin).unwrap()
}

pub(crate) fn set_config(env: &Env, v: &VaultConfig) {
    env.storage().instance().set(&DataKey::Config, v);
}
pub(crate) fn get_config(env: &Env) -> VaultConfig {
    env.storage().instance().get(&DataKey::Config).unwrap()
}

pub(crate) fn set_strategy(env: &Env, v: &StrategyParams) {
    env.storage().instance().set(&DataKey::Strategy, v);
}
pub(crate) fn get_strategy(env: &Env) -> StrategyParams {
    env.storage().instance().get(&DataKey::Strategy).unwrap()
}

pub(crate) fn set_risk(env: &Env, v: &RiskParams) {
    env.storage().instance().set(&DataKey::Risk, v);
}
pub(crate) fn get_risk(env: &Env) -> RiskParams {
    env.storage().instance().get(&DataKey::Risk).unwrap()
}

pub(crate) fn set_fees(env: &Env, v: &FeeConfig) {
    env.storage().instance().set(&DataKey::Fees, v);
}
pub(crate) fn get_fees(env: &Env) -> FeeConfig {
    env.storage().instance().get(&DataKey::Fees).unwrap()
}

pub(crate) fn set_mode(env: &Env, v: &VaultMode) {
    env.storage().instance().set(&DataKey::Mode, v);
}
pub(crate) fn get_mode(env: &Env) -> VaultMode {
    env.storage().instance().get(&DataKey::Mode).unwrap()
}

pub(crate) fn set_total_shares(env: &Env, v: i128) {
    env.storage().instance().set(&DataKey::TotalShares, &v);
}
pub(crate) fn get_total_shares(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::TotalShares)
        .unwrap_or(0)
}

// ---- persistent state (the position + per-user balances) ----

pub(crate) fn set_position(env: &Env, v: &Position) {
    env.storage().persistent().set(&DataKey::Position, v);
}
pub(crate) fn get_position(env: &Env) -> Option<Position> {
    env.storage().persistent().get(&DataKey::Position)
}

pub(crate) fn set_shares(env: &Env, owner: &Address, v: i128) {
    env.storage()
        .persistent()
        .set(&DataKey::Shares(owner.clone()), &v);
}
pub(crate) fn get_shares(env: &Env, owner: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Shares(owner.clone()))
        .unwrap_or(0)
}
